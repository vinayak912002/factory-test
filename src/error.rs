use std::fmt;

#[derive(Debug)]
pub enum TldrError {
    PageNotFound(String),
    CacheNotFound,
    NetworkError(String),
    FileNotFound(String),
    NoArguments,
}

impl fmt::Display for TldrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TldrError::PageNotFound(command) => write!(f, "page not found: {command}"),
            TldrError::CacheNotFound => write!(f, "cache not found"),
            TldrError::NetworkError(message) => write!(f, "network error: {message}"),
            TldrError::FileNotFound(path) => write!(f, "file not found: {path}"),
            TldrError::NoArguments => write!(f, "no arguments given"),
        }
    }
}

impl std::error::Error for TldrError {}
