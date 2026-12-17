use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DomainError {
    Validation(String),
    NotFound(String),
    InvalidTransition(String),
    Payment(String),
    Storage(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DomainError::Validation(m)
            | DomainError::NotFound(m)
            | DomainError::InvalidTransition(m)
            | DomainError::Payment(m)
            | DomainError::Storage(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for DomainError {}

pub(crate) fn invalid(message: impl Into<String>) -> DomainError {
    DomainError::Validation(message.into())
}
