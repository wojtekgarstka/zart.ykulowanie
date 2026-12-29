use crate::db::{generate_id, now_iso};
use crate::models::*;
use anyhow::{Context, Result};
use regex::Regex;
use scraper::{Html, Selector};
use std::path::Path;

pub struct ParsedAct {
    pub title: String,
    pub short_title: Option<String>,
    pub eli: Option<String>,
    pub year: Option<i32>,
    pub position: Option<i32>,
    pub act_type: Option<String>,
    pub articles: Vec<ParsedArticle>,
}

pub struct ParsedArticle {
    pub number: String,
    pub label: String,
    pub content: String,
}

pub fn parse_html_file(path: &Path) -> Result<ParsedAct> {
    let content = std::fs::read_to_string(path)
        .context("Failed to read HTML file")?;
    parse_html_content(&content)
}

pub fn parse_html_content(content: &str) -> Result<ParsedAct> {
    let document = Html::parse_document(content);

    let title = extract_title(&document);
    let eli = extract_eli(&document);
    let (year, position) = extract_year_position(&document, &title);
    let act_type = extract_act_type(&title);
    let short_title = extract_short_title(&document);

    let articles = extract_articles(&document)?;

    Ok(ParsedAct {
        title,
        short_title,
        eli,
        year,
        position,
        act_type,
        articles,
    })
}

pub fn parse_pdf_file(path: &Path) -> Result<ParsedAct> {
    let content = pdf_extract::extract_text(path)
        .context("Failed to extract text from PDF")?;
    parse_text_content(&content)
}

pub fn parse_text_content(content: &str) -> Result<ParsedAct> {
    let lines: Vec<&str> = content.lines().collect();

    let title = lines
        .iter()
        .find(|l| {
            let lower = l.to_lowercase();
            lower.contains("ustawa") || lower.contains("rozporządzenie") || lower.contains("kodeks")
        })
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| "Unknown Act".to_string());

    let act_type = extract_act_type(&title);
    let (year, position) = extract_year_position_from_text(&title);

    let articles = extract_articles_from_text(&lines)?;

    Ok(ParsedAct {
        title,
        short_title: None,
        eli: None,
        year,
        position,
        act_type,
        articles,
    })
}

fn extract_title(document: &Html) -> String {
    let selectors = [
        "h1",
        ".title",
        ".act-title",
        "title",
        "h2",
        ".naglowek",
        ".tytul",
    ];

    for sel in &selectors {
        if let Ok(selector) = Selector::parse(sel) {
            if let Some(el) = document.select(&selector).next() {
                let text = el.text().collect::<Vec<_>>().join(" ").trim().to_string();
                if !text.is_empty() && text.len() > 10 {
                    return text;
                }
            }
        }
    }

    "Unknown Act".to_string()
}

fn extract_short_title(document: &Html) -> Option<String> {
    let selector = Selector::parse(".short-title, .skrot, [data-short-title]").ok()?;
    document
        .select(&selector)
        .next()
        .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
        .filter(|s| !s.is_empty())
}

fn extract_eli(document: &Html) -> Option<String> {
    let selector = Selector::parse("[data-eli], .eli, .identifier").ok()?;
    document
        .select(&selector)
        .next()
        .map(|el| el.text().collect::<Vec<_>>().join(" ").trim().to_string())
        .filter(|s| !s.is_empty())
}

fn extract_act_type(title: &str) -> Option<String> {
    let lower = title.to_lowercase();
    if lower.contains("ustawa") {
        Some("ustawa".to_string())
    } else if lower.contains("rozporządzenie") {
        Some("rozporządzenie".to_string())
    } else if lower.contains("kodeks") {
        Some("kodeks".to_string())
    } else if lower.contains("zarządzenie") {
        Some("zarządzenie".to_string())
    } else if lower.contains("uchwała") {
        Some("uchwała".to_string())
    } else {
        None
    }
}

fn extract_year_position(_document: &Html, title: &str) -> (Option<i32>, Option<i32>) {
    extract_year_position_from_text(title)
}

fn extract_year_position_from_text(text: &str) -> (Option<i32>, Option<i32>) {
    let re = Regex::new(r"(\d{4})\s*r?\.?\s*\(?[A-Z]*\.?[A-Z]*\.?\s*(\d{4})?\s*(?:poz\.?)?\s*(\d+)").unwrap();
    if let Some(caps) = re.captures(text) {
        let year = caps.get(1).and_then(|m| m.as_str().parse().ok());
        let position = caps.get(3).and_then(|m| m.as_str().parse().ok());
        return (year, position);
    }

    let pos_re = Regex::new(r"poz\.?\s*(\d+)").unwrap();
    let position = pos_re
        .captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok());

    let year_re = Regex::new(r"\b(19\d{2}|20\d{2})\b").unwrap();
    let year = year_re
        .captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok());

    (year, position)
}

fn extract_articles(document: &Html) -> Result<Vec<ParsedArticle>> {
    let mut articles = Vec::new();

    let article_selectors = [
        "[data-article]",
        ".article",
        ".art",
        "[id^='art']",
        ".paragraph",
        "section.article",
    ];

    for sel in &article_selectors {
        if let Ok(selector) = Selector::parse(sel) {
            let elements: Vec<_> = document.select(&selector).collect();
            if !elements.is_empty() {
                for (idx, el) in elements.iter().enumerate() {
                    let number = extract_article_number(el, idx);
                    let label = format!("Art. {}", number);
                    let content = extract_article_content(el);
                    if !content.is_empty() {
                        articles.push(ParsedArticle {
                            number,
                            label,
                            content,
                        });
                    }
                }
                if !articles.is_empty() {
                    return Ok(articles);
                }
            }
        }
    }

    extract_articles_by_pattern(document)
}

/// Extract article content, excluding label elements like "Art. 1." headers.
/// This prevents the reference detector from finding the label as a self-reference.
fn extract_article_content(el: &scraper::ElementRef) -> String {
    // First try content-specific child selectors
    let content_selectors = [
        ".article-content",
        ".article-body",
        ".content",
        "[data-content]",
        ".text",
        ".article-text",
    ];
    for sel in &content_selectors {
        if let Ok(selector) = Selector::parse(sel) {
            let contents: Vec<String> = el
                .select(&selector)
                .map(|c| c.text().collect::<Vec<_>>().join(" "))
                .filter(|s| !s.trim().is_empty())
                .collect();
            if !contents.is_empty() {
                return contents.join("\n").trim().to_string();
            }
        }
    }

    // Fallback: extract all text, then strip leading article label pattern.
    // Only strips at the very start to avoid removing legitimate content.
    let all_text = el.text().collect::<Vec<_>>().join("\n");
    strip_leading_article_label(&all_text)
}

/// Remove a leading "Art. N." / "Art. N" label from text.
/// Only strips the first occurrence at the start of the text.
fn strip_leading_article_label(text: &str) -> String {
    let re = Regex::new(r"^\s*[Aa]rt\.?\s*\d+[a-zA-Z]?\.?\s*").unwrap();
    re.replace(text, "").trim().to_string()
}

fn extract_article_number(el: &scraper::ElementRef, idx: usize) -> String {
    if let Some(attr) = el.value().attr("data-number") {
        return attr.to_string();
    }
    if let Some(attr) = el.value().attr("data-article-number") {
        return attr.to_string();
    }

    let text = el.text().collect::<Vec<_>>().join(" ");
    let re = Regex::new(r"[Aa]rt\.?\s*(\d+[a-zA-Z]?)").unwrap();
    if let Some(caps) = re.captures(&text) {
        if let Some(m) = caps.get(1) {
            return m.as_str().to_string();
        }
    }

    (idx + 1).to_string()
}

fn extract_articles_by_pattern(document: &Html) -> Result<Vec<ParsedArticle>> {
    let body = document
        .select(&Selector::parse("body").unwrap())
        .next()
        .map(|el| el.text().collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();

    let lines: Vec<&str> = body.lines().collect();
    extract_articles_from_text(&lines)
}

fn extract_articles_from_text(lines: &[&str]) -> Result<Vec<ParsedArticle>> {
    let mut articles = Vec::new();
    let article_re = Regex::new(r"^\s*[Aa]rt\.?\s*(\d+[a-zA-Z]?)\.?\s*").unwrap();

    let mut current_number: Option<String> = None;
    let mut current_content = String::new();

    for line in lines {
        if let Some(caps) = article_re.captures(line) {
            if let Some(num) = current_number.take() {
                articles.push(ParsedArticle {
                    label: format!("Art. {}", num),
                    number: num,
                    content: current_content.trim().to_string(),
                });
                current_content.clear();
            }
            current_number = caps.get(1).map(|m| m.as_str().to_string());
            let rest = &line[caps.get(0).unwrap().end()..];
            current_content.push_str(rest);
            current_content.push('\n');
        } else if current_number.is_some() {
            current_content.push_str(line);
            current_content.push('\n');
        }
    }

    if let Some(num) = current_number {
        articles.push(ParsedArticle {
            label: format!("Art. {}", num),
            number: num,
            content: current_content.trim().to_string(),
        });
    }

    if articles.is_empty() {
        let chunk_size = 2000;
        let chars: Vec<char> = lines.join("\n").chars().collect();
        let mut idx = 0;
        let mut chunk_idx = 1;
        while idx < chars.len() {
            let end = (idx + chunk_size).min(chars.len());
            let chunk: String = chars[idx..end].iter().collect();
            articles.push(ParsedArticle {
                number: chunk_idx.to_string(),
                label: format!("Section {}", chunk_idx),
                content: chunk,
            });
            idx = end;
            chunk_idx += 1;
        }
    }

    Ok(articles)
}

pub fn act_from_parsed(parsed: &ParsedAct, source_path: Option<String>) -> LegalAct {
    let now = now_iso();
    LegalAct {
        id: generate_id(),
        title: parsed.title.clone(),
        short_title: parsed.short_title.clone(),
        eli: parsed.eli.clone(),
        year: parsed.year,
        position: parsed.position,
        act_type: parsed.act_type.clone(),
        source_path,
        content_hash: None,
        created_at: now.clone(),
        updated_at: now,
    }
}

pub fn articles_from_parsed(parsed: &ParsedAct, act_id: &str) -> Vec<Article> {
    parsed
        .articles
        .iter()
        .enumerate()
        .map(|(idx, a)| Article {
            id: generate_id(),
            act_id: act_id.to_string(),
            number: a.number.clone(),
            label: a.label.clone(),
            content: a.content.clone(),
            sort_order: idx as i32,
        })
        .collect()
}
