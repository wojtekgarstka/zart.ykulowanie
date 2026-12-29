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
                .user_agent("PolishLawViewer/0.1.0")
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .unwrap_or_else(|_| reqwest::blocking::Client::new()),
        }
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

    pub fn fetch_act_html(&self, eli: &str) -> Result<String> {
        let url = format!("{}/eli/{}", self.base_url, eli);
        let response = self
            .client
            .get(&url)
            .header("Accept", "text/html")
            .send()
            .context("Failed to fetch act from ELI")?;

        if !response.status().is_success() {
            anyhow::bail!("ELI returned status: {}", response.status());
        }

        response.text().context("Failed to read response body")
    }

    pub fn fetch_act_pdf(&self, eli: &str) -> Result<Vec<u8>> {
        let url = format!("{}/eli/{}", self.base_url, eli);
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
