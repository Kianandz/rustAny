use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum RustAnyError {
    #[error("Walkdir error: {0}")]
    Walkdir(#[from] walkdir::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Invalid project configuration: {0}")]
    InvalidConfig(String),

    #[error("Template error: {0}")]
    Template(String),

    #[error("Target build error: {0}")]
    Build(String),

    #[error("Scanner error: {0}")]
    Scanner(String),

    #[error("Diagram error: {0}")]
    Diagram(String),

    #[error("Path not found: {0}")]
    NotFound(PathBuf),
}

pub type Result<T> = std::result::Result<T, RustAnyError>;
