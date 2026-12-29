use crate::models::*;
use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::Path;
use uuid::Uuid;

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn new(path: &Path) -> Result<Self> {
        let conn = Connection::open(path).context("Failed to open database")?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS acts (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                short_title TEXT,
                eli TEXT,
                year INTEGER,
                position INTEGER,
                act_type TEXT,
                source_path TEXT,
                content_hash TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS articles (
                id TEXT PRIMARY KEY,
                act_id TEXT NOT NULL,
                number TEXT NOT NULL,
                label TEXT NOT NULL,
                content TEXT NOT NULL,
                sort_order INTEGER NOT NULL,
                FOREIGN KEY (act_id) REFERENCES acts(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS cross_references (
                id TEXT PRIMARY KEY,
                source_article_id TEXT NOT NULL,
                target_act_id TEXT,
                target_article_number TEXT,
                target_paragraph TEXT,
                raw_text TEXT NOT NULL,
                start_offset INTEGER NOT NULL,
                end_offset INTEGER NOT NULL,
                ref_type TEXT NOT NULL,
                FOREIGN KEY (source_article_id) REFERENCES articles(id) ON DELETE CASCADE,
                FOREIGN KEY (target_act_id) REFERENCES acts(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS bookmarks (
                id TEXT PRIMARY KEY,
                article_id TEXT NOT NULL,
                act_id TEXT NOT NULL,
                note TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (article_id) REFERENCES articles(id) ON DELETE CASCADE,
                FOREIGN KEY (act_id) REFERENCES acts(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS reading_history (
                id TEXT PRIMARY KEY,
                act_id TEXT NOT NULL,
                article_id TEXT,
                viewed_at TEXT NOT NULL,
                FOREIGN KEY (act_id) REFERENCES acts(id) ON DELETE CASCADE,
                FOREIGN KEY (article_id) REFERENCES articles(id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_articles_act_id ON articles(act_id);
            CREATE INDEX IF NOT EXISTS idx_articles_number ON articles(act_id, number);
            CREATE INDEX IF NOT EXISTS idx_refs_source ON cross_references(source_article_id);
            CREATE INDEX IF NOT EXISTS idx_refs_target ON cross_references(target_act_id, target_article_number);
            CREATE INDEX IF NOT EXISTS idx_bookmarks_article ON bookmarks(article_id);
            CREATE INDEX IF NOT EXISTS idx_history_act ON reading_history(act_id, viewed_at DESC);
            ",
        )?;
        Ok(())
    }

    pub fn insert_act(&self, act: &LegalAct) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO acts (id, title, short_title, eli, year, position, act_type, source_path, content_hash, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                act.id, act.title, act.short_title, act.eli, act.year, act.position,
                act.act_type, act.source_path, act.content_hash, act.created_at, act.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn insert_article(&self, article: &Article) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO articles (id, act_id, number, label, content, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                article.id, article.act_id, article.number, article.label,
                article.content, article.sort_order
            ],
        )?;
        Ok(())
    }

    pub fn insert_reference(&self, reference: &CrossReference) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO cross_references
             (id, source_article_id, target_act_id, target_article_number, target_paragraph, raw_text, start_offset, end_offset, ref_type)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                reference.id, reference.source_article_id, reference.target_act_id,
                reference.target_article_number, reference.target_paragraph, reference.raw_text,
                reference.start_offset, reference.end_offset, reference.ref_type
            ],
        )?;
        Ok(())
    }

    pub fn list_acts(&self) -> Result<Vec<LegalAct>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, short_title, eli, year, position, act_type, source_path, content_hash, created_at, updated_at
             FROM acts ORDER BY title",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(LegalAct {
                id: row.get(0)?,
                title: row.get(1)?,
                short_title: row.get(2)?,
                eli: row.get(3)?,
                year: row.get(4)?,
                position: row.get(5)?,
                act_type: row.get(6)?,
                source_path: row.get(7)?,
                content_hash: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    pub fn get_act(&self, id: &str) -> Result<Option<LegalAct>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, short_title, eli, year, position, act_type, source_path, content_hash, created_at, updated_at
             FROM acts WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map([id], |row| {
            Ok(LegalAct {
                id: row.get(0)?,
                title: row.get(1)?,
                short_title: row.get(2)?,
                eli: row.get(3)?,
                year: row.get(4)?,
                position: row.get(5)?,
                act_type: row.get(6)?,
                source_path: row.get(7)?,
                content_hash: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    pub fn get_articles(&self, act_id: &str) -> Result<Vec<Article>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, act_id, number, label, content, sort_order
             FROM articles WHERE act_id = ?1 ORDER BY sort_order",
        )?;
        let rows = stmt.query_map([act_id], |row| {
            Ok(Article {
                id: row.get(0)?,
                act_id: row.get(1)?,
                number: row.get(2)?,
                label: row.get(3)?,
                content: row.get(4)?,
                sort_order: row.get(5)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    pub fn get_article_by_number(
        &self,
        act_id: &str,
        number: &str,
    ) -> Result<Option<Article>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, act_id, number, label, content, sort_order
             FROM articles WHERE act_id = ?1 AND number = ?2",
        )?;
        let mut rows = stmt.query_map(params![act_id, number], |row| {
            Ok(Article {
                id: row.get(0)?,
                act_id: row.get(1)?,
                number: row.get(2)?,
                label: row.get(3)?,
                content: row.get(4)?,
                sort_order: row.get(5)?,
            })
        })?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    pub fn get_article(&self, id: &str) -> Result<Option<Article>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, act_id, number, label, content, sort_order
             FROM articles WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map([id], |row| {
            Ok(Article {
                id: row.get(0)?,
                act_id: row.get(1)?,
                number: row.get(2)?,
                label: row.get(3)?,
                content: row.get(4)?,
                sort_order: row.get(5)?,
            })
        })?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    pub fn get_references_for_article(
        &self,
        article_id: &str,
    ) -> Result<Vec<CrossReference>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_article_id, target_act_id, target_article_number, target_paragraph, raw_text, start_offset, end_offset, ref_type
             FROM cross_references WHERE source_article_id = ?1",
        )?;
        let rows = stmt.query_map([article_id], |row| {
            Ok(CrossReference {
                id: row.get(0)?,
                source_article_id: row.get(1)?,
                target_act_id: row.get(2)?,
                target_article_number: row.get(3)?,
                target_paragraph: row.get(4)?,
                raw_text: row.get(5)?,
                start_offset: row.get::<_, i64>(6)? as usize,
                end_offset: row.get::<_, i64>(7)? as usize,
                ref_type: row.get(8)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    pub fn resolve_reference(
        &self,
        target_act_id: Option<&str>,
        target_article_number: Option<&str>,
        source_act_id: &str,
    ) -> Result<Option<ReferenceTarget>> {
        let act_id = target_act_id.unwrap_or(source_act_id);
        let act = match self.get_act(act_id)? {
            Some(a) => a,
            None => return Ok(None),
        };

        let article = match target_article_number {
            Some(num) => self.get_article_by_number(act_id, num)?,
            None => None,
        };

        Ok(Some(ReferenceTarget {
            act,
            article,
            paragraph: None,
        }))
    }

    pub fn delete_act(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM acts WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn rename_act(&self, id: &str, new_title: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE acts SET title = ?1, updated_at = ?2 WHERE id = ?3",
            params![new_title, now_iso(), id],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query_map([key], |row| row.get::<_, String>(0))?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings> {
        let mode = self
            .get_setting("reference_mode")?
            .unwrap_or_else(|| "popup".to_string());
        let theme = self
            .get_setting("theme")?
            .unwrap_or_else(|| "light".to_string());
        let font_size = self
            .get_setting("font_size")?
            .and_then(|s| s.parse().ok())
            .unwrap_or(16);
        Ok(AppSettings {
            reference_mode: mode,
            theme,
            font_size,
        })
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<()> {
        self.set_setting("reference_mode", &settings.reference_mode)?;
        self.set_setting("theme", &settings.theme)?;
        self.set_setting("font_size", &settings.font_size.to_string())?;
        Ok(())
    }

    pub fn add_bookmark(&self, article_id: &str, act_id: &str, note: Option<&str>) -> Result<Bookmark> {
        let id = generate_id();
        let now = now_iso();
        self.conn.execute(
            "INSERT OR REPLACE INTO bookmarks (id, article_id, act_id, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, article_id, act_id, note, now],
        )?;
        Ok(Bookmark {
            id,
            article_id: article_id.to_string(),
            act_id: act_id.to_string(),
            note: note.map(|s| s.to_string()),
            created_at: now,
        })
    }

    pub fn remove_bookmark(&self, article_id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM bookmarks WHERE article_id = ?1", [article_id])?;
        Ok(())
    }

    pub fn is_bookmarked(&self, article_id: &str) -> Result<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM bookmarks WHERE article_id = ?1",
            [article_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn list_bookmarks(&self) -> Result<Vec<BookmarkWithArticle>> {
        let mut stmt = self.conn.prepare(
            "SELECT b.id, b.article_id, b.act_id, b.note, b.created_at,
                    a.number, a.label, a.content,
                    act.title as act_title
             FROM bookmarks b
             JOIN articles a ON b.article_id = a.id
             JOIN acts act ON b.act_id = act.id
             ORDER BY b.created_at DESC"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(BookmarkWithArticle {
                bookmark: Bookmark {
                    id: row.get(0)?,
                    article_id: row.get(1)?,
                    act_id: row.get(2)?,
                    note: row.get(3)?,
                    created_at: row.get(4)?,
                },
                article_number: row.get(5)?,
                article_label: row.get(6)?,
                article_content: row.get::<_, String>(7)?.chars().take(200).collect(),
                act_title: row.get(8)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn add_reading_history(&self, act_id: &str, article_id: Option<&str>) -> Result<()> {
        let id = generate_id();
        let now = now_iso();
        self.conn.execute(
            "INSERT INTO reading_history (id, act_id, article_id, viewed_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, act_id, article_id, now],
        )?;
        self.conn.execute(
            "DELETE FROM reading_history WHERE id NOT IN (
                SELECT id FROM reading_history ORDER BY viewed_at DESC LIMIT 100
            )",
            [],
        )?;
        Ok(())
    }

    pub fn get_reading_history(&self, limit: usize) -> Result<Vec<ReadingHistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT h.id, h.act_id, h.article_id, h.viewed_at,
                    act.title as act_title,
                    a.label as article_label
             FROM reading_history h
             JOIN acts act ON h.act_id = act.id
             LEFT JOIN articles a ON h.article_id = a.id
             ORDER BY h.viewed_at DESC
             LIMIT ?1"
        )?;
        let rows = stmt.query_map([limit as i64], |row| {
            Ok(ReadingHistoryEntry {
                id: row.get(0)?,
                act_id: row.get(1)?,
                article_id: row.get(2)?,
                viewed_at: row.get(3)?,
                act_title: row.get(4)?,
                article_label: row.get(5)?,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn search_in_act(&self, act_id: &str, query: &str) -> Result<Vec<SearchResult>> {
        let pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT id, number, label, content FROM articles
             WHERE act_id = ?1 AND (content LIKE ?2 OR label LIKE ?2)
             ORDER BY sort_order"
        )?;
        let rows = stmt.query_map(params![act_id, pattern], |row| {
            let content: String = row.get(3)?;
            let query_lower = query.to_lowercase();
            let content_lower = content.to_lowercase();
            let snippet = if let Some(pos) = content_lower.find(&query_lower) {
                let start = pos.saturating_sub(80);
                let end = (pos + query.len() + 120).min(content.len());
                format!("...{}...", &content[start..end])
            } else {
                content.chars().take(200).collect()
            };
            Ok(SearchResult {
                article_id: row.get(0)?,
                article_number: row.get(1)?,
                article_label: row.get(2)?,
                snippet,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn search_all_acts(&self, query: &str) -> Result<Vec<SearchResult>> {
        let pattern = format!("%{}%", query);
        let mut stmt = self.conn.prepare(
            "SELECT a.id, a.number, a.label, a.content, act.title as act_title, a.act_id
             FROM articles a
             JOIN acts act ON a.act_id = act.id
             WHERE a.content LIKE ?1 OR a.label LIKE ?1 OR act.title LIKE ?1
             ORDER BY act.title, a.sort_order
             LIMIT 100"
        )?;
        let rows = stmt.query_map([pattern], |row| {
            let content: String = row.get(3)?;
            let query_lower = query.to_lowercase();
            let content_lower = content.to_lowercase();
            let snippet = if let Some(pos) = content_lower.find(&query_lower) {
                let start = pos.saturating_sub(80);
                let end = (pos + query.len() + 120).min(content.len());
                format!("...{}...", &content[start..end])
            } else {
                content.chars().take(200).collect()
            };
            Ok(SearchResult {
                article_id: row.get(0)?,
                article_number: row.get(1)?,
                article_label: row.get(2)?,
                snippet,
            })
        })?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn get_last_viewed_act(&self) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT act_id FROM reading_history ORDER BY viewed_at DESC LIMIT 1"
        )?;
        let mut rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        match rows.next() {
            Some(row) => Ok(Some(row?)),
            None => Ok(None),
        }
    }
}

pub fn generate_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}
