use std::fmt;
use std::io;

#[derive(Debug)]
pub enum SorterError {
    Io(io::Error),
    Json(serde_json::Error),
    InvalidPath(String),
    SystemPathBlocked(String),
}

impl fmt::Display for SorterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SorterError::Io(err) => write!(f, "Помилка вводу/виводу: {err}"),
            SorterError::Json(err) => write!(f, "Помилка конфігурації JSON: {err}"),
            SorterError::InvalidPath(msg) => write!(f, "Некоректний шлях: {msg}"),
            SorterError::SystemPathBlocked(msg) => write!(f, "Заблоковано з міркувань безпеки: {msg}"),
        }
    }
}

impl std::error::Error for SorterError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SorterError::Io(err) => Some(err),
            SorterError::Json(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for SorterError {
    fn from(err: io::Error) -> Self {
        SorterError::Io(err)
    }
}

impl From<serde_json::Error> for SorterError {
    fn from(err: serde_json::Error) -> Self {
        SorterError::Json(err)
    }
}

pub type Result<T> = std::result::Result<T, SorterError>;
