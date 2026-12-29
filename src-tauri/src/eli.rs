use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct EliActMeta {
    pub title: String,
    pub year: Option<i32>,
    pub position: Option<i32>,
    #[serde(rename = "type")]
    pub act_type: Option<String>,
    pub eli: Option<String>,
}

pub struct EliClient {
    base_url: String,
    client: reqwest::blocking::Client,
}

impl EliClient {
    pub fn new() -> Self {
        Self {
            base_url: "https://eli.gov.pl".to_string(),
            client: reqwest::blocking::Client::builder()
                .user_agent("PolishLawViewer/0.2.0")
                .timeout(std::time::Duration::from_secs(30))
                .redirect(reqwest::redirect::Policy::limited(10))
                .build()
                .unwrap_or_else(|_| reqwest::blocking::Client::new()),
        }
    }

    /// Normalize ELI identifier: "DU 2023-123" → "DU/2023/123"
    pub fn normalize_eli(eli: &str) -> String {
        let trimmed = eli.trim();
        // Already has slashes — keep as-is
        if trimmed.contains('/') {
            return trimmed.to_string();
        }
        // Replace spaces and dashes with slashes: "DU 2023-123" → "DU/2023/123"
        trimmed
            .replace(' ', "/")
            .replace('-', "/")
            .split('/')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    }

    pub fn search_acts(&self, query: &str) -> Result<Vec<EliActMeta>> {
        let url = format!(
            "{}/api/search?q={}",
            self.base_url,
            urlencoding::encode(query)
        );
        let response = self
            .client
            .get(&url)
            .send()
            .context("Failed to send request to ELI API")?;

        if !response.status().is_success() {
            anyhow::bail!("ELI API returned status: {}", response.status());
        }

        let acts: Vec<EliActMeta> = response
            .json()
            .context("Failed to parse ELI API response")?;
        Ok(acts)
    }

    /// Fetch the actual act text (HTML) from ELI.
    /// Uses the /ogl (ogłoszony) endpoint which serves the announced text.
    pub fn fetch_act_html(&self, eli: &str) -> Result<String> {
        let normalized = Self::normalize_eli(eli);

        // Try the /ogl endpoint first (announced text in HTML)
        let urls = [
            format!("{}/eli/{}/ogl/pol/html", self.base_url, normalized),
            format!("{}/eli/{}/ogl", self.base_url, normalized),
            format!("{}/eli/{}", self.base_url, normalized),
        ];

        let mut last_error = String::new();
        for url in &urls {
            let response = match self
                .client
                .get(url)
                .header("Accept", "text/html,application/xhtml+xml")
                .send()
            {
                Ok(r) => r,
                Err(e) => {
                    last_error = format!("Request to {} failed: {}", url, e);
                    continue;
                }
            };

            if !response.status().is_success() {
                last_error = format!("{} returned status {}", url, response.status());
                continue;
            }

            let content_type = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();

            let body = response.text().context("Failed to read response body")?;

            // Skip JSON/JSON-LD responses — we want actual HTML content
            if content_type.contains("json") || body.trim_start().starts_with('{') || body.trim_start().starts_with("[") {
                last_error = format!("{} returned JSON metadata, not act text", url);
                continue;
            }

            // Basic sanity check: should contain some HTML
            if !body.contains('<') || body.len() < 500 {
                last_error = format!("{} returned too little content ({} bytes)", url, body.len());
                continue;
            }

            return Ok(body);
        }

        anyhow::bail!(
            "Could not fetch act text for '{}'. Try the full ELI identifier (e.g., DU/2023/123). Last error: {}",
            normalized,
            last_error
        )
    }

    pub fn fetch_act_pdf(&self, eli: &str) -> Result<Vec<u8>> {
        let normalized = Self::normalize_eli(eli);
        let url = format!("{}/eli/{}/ogl/pol/pdf", self.base_url, normalized);
        let response = self
            .client
            .get(&url)
            .header("Accept", "application/pdf")
            .send()
            .context("Failed to fetch PDF from ELI")?;

        if !response.status().is_success() {
            anyhow::bail!("ELI returned status: {}", response.status());
        }

        response
            .bytes()
            .map(|b| b.to_vec())
            .context("Failed to read PDF bytes")
    }
}

impl Default for EliClient {
    fn default() -> Self {
        Self::new()
    }
}
