use std::sync::PoisonError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Connection pool error: {0}")]
    Pool(#[from] r2d2::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Mutex lock error: {0}")]
    MutexLock(String),
}

// 为 PoisonError 实现 From trait
impl<T> From<PoisonError<T>> for DbError {
    fn from(err: PoisonError<T>) -> Self {
        DbError::MutexLock(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, DbError>;
