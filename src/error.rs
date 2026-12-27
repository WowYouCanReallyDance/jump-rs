use thiserror::Error;

use crate::i18n;

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Serde(#[from] serde_json::Error),

    #[error("{0}")]
    Config(String),

    #[error("{}", i18n::t("error.no_home"))]
    NoHomeDir,

    #[error("{0}")]
    InvalidPath(String),

    #[error("{0}")]
    InvalidArgs(String),

    #[error("{0}")]
    NotFound(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    pub fn invalid_args(msg: impl Into<String>) -> Self {
        Self::InvalidArgs(msg.into())
    }

    pub fn invalid_path(path: &str) -> Self {
        Self::InvalidPath(i18n::tf("error.invalid_path", &[("path", path)]))
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }

    pub fn config(msg: impl Into<String>) -> Self {
        Self::Config(msg.into())
    }
}
