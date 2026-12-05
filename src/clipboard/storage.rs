use std::{fs, path::Path, time::Duration};

#[cfg(test)]
use std::collections::VecDeque;

use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use super::item::ClipItem;

pub(super) const MAX_HISTORY: usize = 500;

pub(super) struct Storage {
    connection: Connection,
}

impl Storage {
    pub(super) fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }

        let mut connection = Connection::open(path).map_err(|error| error.to_string())?;

        connection
            .busy_timeout(Duration::from_secs(15))
            .map_err(|error| error.to_string())?;

        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;

        transaction
            .execute_batch(include_str!("schema.sql"))
            .map_err(|error| error.to_string())?;

        // A primeira versão do ClipX não tinha a coluna de propriedade de arquivos.
        let has_file_owner = transaction
            .prepare("PRAGMA table_info(clips)")
            .and_then(|mut statement| {
                let columns = statement.query_map([], |row| row.get::<_, String>(1))?;

                columns.collect::<rusqlite::Result<Vec<_>>>()
            })
            .map_err(|error| error.to_string())?
            .iter()
            .any(|column| column == "file_owner");

        if !has_file_owner {
            transaction
                .execute("ALTER TABLE clips ADD COLUMN file_owner TEXT", [])
                .map_err(|error| error.to_string())?;
        }

        transaction.commit().map_err(|error| error.to_string())?;

        Ok(Self { connection })
    }

    #[cfg(test)]
    pub(super) fn load(&self) -> Result<VecDeque<String>, String> {
        self.load_items()
            .map(|items| items.into_iter().map(|item| item.content).collect())
    }

    pub(super) fn load_items(&self) -> Result<Vec<ClipItem>, String> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT id, content, type, language, is_pinned, char_count, line_count,
                        created_at, updated_at FROM clips
                 WHERE type != 'image'
                 ORDER BY is_pinned DESC, updated_at DESC, id DESC",
            )
            .map_err(|error| error.to_string())?;

        statement
            .query_map([], |row| {
                Ok(ClipItem {
                    id: row.get(0)?,
                    content: row.get(1)?,
                    kind: row.get(2)?,
                    language: row.get(3)?,
                    is_pinned: row.get(4)?,
                    char_count: row.get::<_, i64>(5)?.max(0) as usize,
                    line_count: row.get::<_, i64>(6)?.max(1) as usize,
                    created_at: row.get(7)?,
                    updated_at: row.get(8)?,
                })
            })
            .and_then(|rows| rows.collect())
            .map_err(|error| error.to_string())
    }

    pub(super) fn toggle_pin(&mut self, id: i64) -> Result<(), String> {
        self.connection.execute(
            "UPDATE clips SET is_pinned = CASE WHEN is_pinned = 1 THEN 0 ELSE 1 END WHERE id = ?1", [id],
        ).map(|_| ()).map_err(|error| error.to_string())
    }

    pub(super) fn delete(&mut self, id: i64) -> Result<(), String> {
        self.connection
            .execute("DELETE FROM clips WHERE id = ?1 AND type != 'image'", [id])
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    pub(super) fn restore(&mut self, item: &ClipItem) -> Result<(), String> {
        let hash = format!("{:x}", Sha256::digest(item.content.as_bytes()));

        self.connection
            .execute(
                "INSERT OR IGNORE INTO clips (
                id, content, content_hash, type, language, is_pinned,
                char_count, line_count, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9,
                       STRFTIME('%Y-%m-%d %H:%M:%f', 'now'))",
                params![
                    item.id,
                    item.content,
                    hash,
                    item.kind,
                    item.language,
                    item.is_pinned,
                    item.char_count as i64,
                    item.line_count as i64,
                    item.created_at
                ],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    pub(super) fn touch(&mut self, id: i64) -> Result<(), String> {
        self.connection
            .execute(
                "UPDATE clips SET updated_at = MAX(STRFTIME('%Y-%m-%d %H:%M:%f', 'now'),
                COALESCE((SELECT STRFTIME('%Y-%m-%d %H:%M:%f', MAX(updated_at), '+0.001 seconds')
                          FROM clips), '')) WHERE id = ?1",
                [id],
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    pub(super) fn save_text(&mut self, content: &str) -> Result<(), String> {
        if content.trim().is_empty() {
            return Ok(());
        }

        let hash = format!("{:x}", Sha256::digest(content.as_bytes()));
        let detection = super::detector::detect(content);

        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;

        transaction
            .execute(
                "INSERT INTO clips (
                    content, content_hash, type, language, is_pinned,
                    char_count, line_count, created_at, updated_at, file_owner
                 ) VALUES (?1, ?2, ?5, ?6, 0, ?3, ?4, CURRENT_TIMESTAMP,
                           MAX(STRFTIME('%Y-%m-%d %H:%M:%f', 'now'), COALESCE(
                               (SELECT STRFTIME('%Y-%m-%d %H:%M:%f', MAX(updated_at),
                                               '+0.001 seconds') FROM clips), ''
                           )), NULL)
                 ON CONFLICT(content_hash) DO UPDATE SET
                    updated_at = excluded.updated_at,
                    type = CASE WHEN clips.type = 'text' THEN excluded.type ELSE clips.type END,
                    language = COALESCE(clips.language, excluded.language)",
                params![
                    content,
                    hash,
                    content.chars().count() as i64,
                    line_count(content) as i64,
                    detection.kind,
                    detection.language
                ],
            )
            .map_err(|error| error.to_string())?;

        transaction
            .execute(
                "DELETE FROM clips
                 WHERE is_pinned = 0 AND id NOT IN (
                    SELECT id FROM clips WHERE is_pinned = 0
                    ORDER BY updated_at DESC, id DESC LIMIT ?1
                 )",
                [MAX_HISTORY as i64],
            )
            .map_err(|error| error.to_string())?;

        transaction.commit().map_err(|error| error.to_string())
    }
}

/// Equivalente a len(content.splitlines()) or 1 no Python, inclusive CRLF.
fn line_count(content: &str) -> usize {
    let mut chars = content.chars().peekable();
    let mut lines = 0;
    let mut ended_with_break = false;

    while let Some(character) = chars.next() {
        ended_with_break = matches!(
            character,
            '\n' | '\r' | '\u{000b}' | '\u{000c}' | '\u{001c}'
                ..='\u{001e}' | '\u{0085}' | '\u{2028}' | '\u{2029}'
        );

        if ended_with_break {
            lines += 1;

            if character == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
        }
    }

    (lines + usize::from(!ended_with_break)).max(1)
}

#[cfg(test)]
#[path = "storage_tests.rs"]
mod tests;
