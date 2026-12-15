//! Recording history: one JSON file in the app data directory, newest record first.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub created_ms: u64,
    pub seconds: u32,
    pub model: String,
    pub language: String,
    pub transcript: String,
    #[serde(default)]
    pub report: String,
}

/// Owns the history file. Every change rewrites it, so callers keep one `History` behind a lock.
// ponytail: whole-file rewrite on each change. Move to one file per record (or SQLite) if histories reach tens of MB.
pub struct History {
    path: PathBuf,
}

impl History {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// A missing file is an empty history. An unreadable one is moved aside, never overwritten.
    pub fn list(&self) -> io::Result<Vec<Record>> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        match serde_json::from_str(&text) {
            Ok(records) => Ok(records),
            Err(_) => {
                fs::rename(&self.path, self.path.with_extension("corrupt.json"))?;
                Ok(Vec::new())
            }
        }
    }

    pub fn get(&self, id: &str) -> io::Result<Option<Record>> {
        Ok(self.list()?.into_iter().find(|record| record.id == id))
    }

    /// Inserts the record, or replaces the one with the same id.
    pub fn put(&mut self, record: Record) -> io::Result<()> {
        let mut records = self.list()?;
        match records.iter_mut().find(|existing| existing.id == record.id) {
            Some(existing) => *existing = record,
            None => records.insert(0, record),
        }
        self.save(&records)
    }

    pub fn set_report(&mut self, id: &str, report: &str) -> io::Result<()> {
        let mut records = self.list()?;
        let record = records
            .iter_mut()
            .find(|record| record.id == id)
            .ok_or(io::ErrorKind::NotFound)?;
        record.report = report.to_string();
        self.save(&records)
    }

    pub fn remove(&mut self, id: &str) -> io::Result<()> {
        let mut records = self.list()?;
        records.retain(|record| record.id != id);
        self.save(&records)
    }

    pub fn clear(&mut self) -> io::Result<()> {
        self.save(&[])
    }

    /// Adds records whose id is not stored yet. Returns how many were added.
    pub fn import(&mut self, incoming: Vec<Record>) -> io::Result<usize> {
        let mut records = self.list()?;
        let before = records.len();
        for record in incoming {
            if records.iter().all(|existing| existing.id != record.id) {
                records.push(record);
            }
        }
        records.sort_by_key(|record| std::cmp::Reverse(record.created_ms));
        self.save(&records)?;
        Ok(records.len() - before)
    }

    /// Writes a temporary file and renames it, so a crash never leaves a half-written history.
    fn save(&self, records: &[Record]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temporary = self.path.with_extension("tmp");
        let mut file = fs::File::create(&temporary)?;
        file.write_all(&serde_json::to_vec(records)?)?;
        file.sync_all()?;
        fs::rename(temporary, &self.path)
    }
}
