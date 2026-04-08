use core::fmt;
pub enum AppError {
    NotFound(String),
    AlreadyExists(String),
    InvalidInput(String),
    SystemError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound(e) => write!(f, "Cannot find item with name: {e}"),
            AppError::AlreadyExists(name) => write!(f, "Already exists: {name}"),
            AppError::InvalidInput(e) => write!(f, "{e}"),
            AppError::SystemError(e) => write!(f, "{e}"),
        }
    }
}
