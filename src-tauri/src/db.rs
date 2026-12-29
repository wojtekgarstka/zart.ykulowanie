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

            CREATE INDEX IF NOT EXISTS idx_articles_act_id ON articles(act_id);
            CREATE INDEX IF NOT EXISTS idx_articles_number ON articles(act_id, number);
            CREATE INDEX IF NOT EXISTS idx_refs_source ON cross_references(source_article_id);
            CREATE INDEX IF NOT EXISTS idx_refs_target ON cross_references(target_act_id, target_article_number);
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
}

pub fn generate_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}
