use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalAct {
    pub id: String,
    pub title: String,
    pub short_title: Option<String>,
    pub eli: Option<String>,
    pub year: Option<i32>,
    pub position: Option<i32>,
    pub act_type: Option<String>,
    pub source_path: Option<String>,
    pub content_hash: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Article {
    pub id: String,
    pub act_id: String,
    pub number: String,
    pub label: String,
    pub content: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossReference {
    pub id: String,
    pub source_article_id: String,
    pub target_act_id: Option<String>,
    pub target_article_number: Option<String>,
    pub target_paragraph: Option<String>,
    pub raw_text: String,
    pub start_offset: usize,
    pub end_offset: usize,
    pub ref_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActWithArticles {
    pub act: LegalAct,
    pub articles: Vec<Article>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReferenceTarget {
    pub act: LegalAct,
    pub article: Option<Article>,
    pub paragraph: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    pub act_id: String,
    pub title: String,
    pub articles_count: usize,
    pub references_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub reference_mode: String,
    pub theme: String,
    pub font_size: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub article_id: String,
    pub act_id: String,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkWithArticle {
    pub bookmark: Bookmark,
    pub article_number: String,
    pub article_label: String,
    pub article_content: String,
    pub act_title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingHistoryEntry {
    pub id: String,
    pub act_id: String,
    pub article_id: Option<String>,
    pub viewed_at: String,
    pub act_title: String,
    pub article_label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub article_id: String,
    pub article_number: String,
    pub article_label: String,
    pub snippet: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            reference_mode: "popup".to_string(),
            theme: "light".to_string(),
            font_size: 16,
        }
    }
}
