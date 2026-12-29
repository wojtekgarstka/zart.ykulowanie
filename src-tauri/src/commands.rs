use crate::db::Db;
use crate::eli::EliClient;
use crate::models::*;
use crate::parser;
use crate::references::ReferenceDetector;
use anyhow::Result;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

pub struct AppState {
    pub db: Mutex<Db>,
    pub detector: ReferenceDetector,
}

impl AppState {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let db = Db::new(&db_path)?;
        Ok(Self {
            db: Mutex::new(db),
            detector: ReferenceDetector::new(),
        })
    }
}

#[tauri::command]
pub fn list_acts(state: State<AppState>) -> Result<Vec<LegalAct>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_acts().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_act(state: State<AppState>, id: String) -> Result<ActWithArticles, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let act = db
        .get_act(&id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Act not found".to_string())?;
    let articles = db.get_articles(&id).map_err(|e| e.to_string())?;
    Ok(ActWithArticles { act, articles })
}

#[tauri::command]
pub fn get_article(
    state: State<AppState>,
    article_id: String,
) -> Result<(Article, Vec<CrossReference>), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let article = db
        .get_article(&article_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Article not found".to_string())?;
    let refs = db
        .get_references_for_article(&article_id)
        .map_err(|e| e.to_string())?;
    Ok((article, refs))
}

#[tauri::command]
pub fn resolve_reference(
    state: State<AppState>,
    target_act_id: Option<String>,
    target_article_number: Option<String>,
    source_act_id: String,
) -> Result<Option<ReferenceTarget>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.resolve_reference(
        target_act_id.as_deref(),
        target_article_number.as_deref(),
        &source_act_id,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_file(state: State<AppState>, path: String) -> Result<ImportResult, String> {
    let path_buf = PathBuf::from(&path);
    let extension = path_buf
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let parsed = match extension.as_str() {
        "html" | "htm" => parser::parse_html_file(&path_buf).map_err(|e| e.to_string())?,
        "pdf" => parser::parse_pdf_file(&path_buf).map_err(|e| e.to_string())?,
        "txt" => {
            let content = std::fs::read_to_string(&path_buf).map_err(|e| e.to_string())?;
            parser::parse_text_content(&content).map_err(|e| e.to_string())?
        }
        _ => return Err(format!("Unsupported file type: {}", extension)),
    };

    let act = parser::act_from_parsed(&parsed, Some(path.clone()));
    let articles = parser::articles_from_parsed(&parsed, &act.id);

    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.insert_act(&act).map_err(|e| e.to_string())?;

    let mut refs_count = 0;
    for article in &articles {
        db.insert_article(article).map_err(|e| e.to_string())?;

        let refs = state.detector.detect(&article.content, &article.id);
        for reference in &refs {
            db.insert_reference(reference).map_err(|e| e.to_string())?;
        }
        refs_count += refs.len();
    }

    Ok(ImportResult {
        act_id: act.id,
        title: act.title,
        articles_count: articles.len(),
        references_count: refs_count,
    })
}

#[tauri::command]
pub fn import_from_eli(state: State<AppState>, eli: String) -> Result<ImportResult, String> {
    let client = EliClient::new();
    let html = client.fetch_act_html(&eli).map_err(|e| e.to_string())?;
    let parsed = parser::parse_html_content(&html).map_err(|e| e.to_string())?;

    let act = parser::act_from_parsed(&parsed, None);
    let articles = parser::articles_from_parsed(&parsed, &act.id);

    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.insert_act(&act).map_err(|e| e.to_string())?;

    let mut refs_count = 0;
    for article in &articles {
        db.insert_article(article).map_err(|e| e.to_string())?;

        let refs = state.detector.detect(&article.content, &article.id);
        for reference in &refs {
            db.insert_reference(reference).map_err(|e| e.to_string())?;
        }
        refs_count += refs.len();
    }

    Ok(ImportResult {
        act_id: act.id,
        title: act.title,
        articles_count: articles.len(),
        references_count: refs_count,
    })
}

#[tauri::command]
pub fn delete_act(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_act(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<AppSettings, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(state: State<AppState>, settings: AppSettings) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.save_settings(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_acts_eli(query: String) -> Result<Vec<serde_json::Value>, String> {
    let client = EliClient::new();
    let acts = client.search_acts(&query).map_err(|e| e.to_string())?;
    let values: Vec<serde_json::Value> = acts
        .iter()
        .map(|a| {
            serde_json::json!({
                "title": a.title,
                "year": a.year,
                "position": a.position,
                "type": a.act_type,
                "eli": a.eli,
            })
        })
        .collect();
    Ok(values)
}

#[tauri::command]
pub fn rescan_references(state: State<AppState>, act_id: String) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let articles = db.get_articles(&act_id).map_err(|e| e.to_string())?;

    let mut count = 0;
    for article in &articles {
        let refs = state.detector.detect(&article.content, &article.id);
        for reference in &refs {
            db.insert_reference(reference).map_err(|e| e.to_string())?;
        }
        count += refs.len();
    }
    Ok(count)
}

#[tauri::command]
pub fn add_bookmark(
    state: State<AppState>,
    article_id: String,
    act_id: String,
    note: Option<String>,
) -> Result<Bookmark, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.add_bookmark(&article_id, &act_id, note.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_bookmark(state: State<AppState>, article_id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.remove_bookmark(&article_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn is_bookmarked(state: State<AppState>, article_id: String) -> Result<bool, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.is_bookmarked(&article_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_bookmarks(state: State<AppState>) -> Result<Vec<BookmarkWithArticle>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_bookmarks().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_reading_history(
    state: State<AppState>,
    act_id: String,
    article_id: Option<String>,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.add_reading_history(&act_id, article_id.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_reading_history(
    state: State<AppState>,
    limit: Option<usize>,
) -> Result<Vec<ReadingHistoryEntry>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_reading_history(limit.unwrap_or(20))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_in_act(
    state: State<AppState>,
    act_id: String,
    query: String,
) -> Result<Vec<SearchResult>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.search_in_act(&act_id, &query).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_all_acts(
    state: State<AppState>,
    query: String,
) -> Result<Vec<SearchResult>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.search_all_acts(&query).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_last_viewed_act(state: State<AppState>) -> Result<Option<String>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_last_viewed_act().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_article_reference_count(
    state: State<AppState>,
    article_id: String,
) -> Result<usize, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let refs = db
        .get_references_for_article(&article_id)
        .map_err(|e| e.to_string())?;
    Ok(refs.len())
}

#[tauri::command]
pub fn load_demo(state: State<AppState>) -> Result<ImportResult, String> {
    let demo_html = include_str!("../../demo/regulamin_sejmu_demo.html");
    let parsed = parser::parse_html_content(demo_html).map_err(|e| e.to_string())?;

    let act = parser::act_from_parsed(&parsed, Some("demo://regulamin_sejmu".to_string()));
    let articles = parser::articles_from_parsed(&parsed, &act.id);

    let db = state.db.lock().map_err(|e| e.to_string())?;

    if let Some(existing) = db.list_acts().map_err(|e| e.to_string())?
        .iter()
        .find(|a| a.source_path.as_deref() == Some("demo://regulamin_sejmu"))
    {
        return Ok(ImportResult {
            act_id: existing.id.clone(),
            title: existing.title.clone(),
            articles_count: db.get_articles(&existing.id).map_err(|e| e.to_string())?.len(),
            references_count: 0,
        });
    }

    db.insert_act(&act).map_err(|e| e.to_string())?;

    let mut refs_count = 0;
    for article in &articles {
        db.insert_article(article).map_err(|e| e.to_string())?;

        let refs = state.detector.detect(&article.content, &article.id);
        for reference in &refs {
            db.insert_reference(reference).map_err(|e| e.to_string())?;
        }
        refs_count += refs.len();
    }

    Ok(ImportResult {
        act_id: act.id,
        title: act.title,
        articles_count: articles.len(),
        references_count: refs_count,
    })
}

pub fn app_state(db_path: PathBuf) -> Result<AppState> {
    AppState::new(db_path)
}

#[tauri::command]
pub fn rename_act(state: State<AppState>, id: String, new_title: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.rename_act(&id, &new_title).map_err(|e| e.to_string())
}
