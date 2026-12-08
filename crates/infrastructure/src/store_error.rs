use rusqlite::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum StoreError {
    Io(String),
    Sqlite(String),
    MissingDatabase,
    Schema(String),
    Conflict(String),
    NotFound(String),
    InvalidInput(String),
}

impl Display for StoreError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(message) => write!(formatter, "I/O error: {message}"),
            Self::Sqlite(message) => write!(formatter, "SQLite error: {message}"),
            Self::MissingDatabase => {
                formatter.write_str("database does not exist; run 'fwalk init' first")
            }
            Self::Schema(message) => write!(formatter, "database schema error: {message}"),
            Self::Conflict(message) => write!(formatter, "conflict: {message}"),
            Self::NotFound(message) => write!(formatter, "not found: {message}"),
            Self::InvalidInput(message) => write!(formatter, "invalid input: {message}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<Error> for StoreError {
    fn from(error: Error) -> Self {
        Self::Sqlite(error.to_string())
    }
}
