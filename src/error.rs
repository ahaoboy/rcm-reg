use thiserror::Error;

pub type Result<T> = std::result::Result<T, RcmError>;

#[derive(Error, Debug)]
pub enum RcmError {
    #[error("Registry error: {0}")]
    Registry(String),

    #[error("Registry key not found: {0}")]
    RegistryKeyNotFound(String),

    #[error("Process error: {0}")]
    Process(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl RcmError {
    pub fn is_registry_not_found(&self) -> bool {
        matches!(self, Self::RegistryKeyNotFound(_))
    }
}
