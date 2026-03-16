use std::fmt;

/// Errors that can occur during node identity operations.
#[derive(Debug, Clone)]
pub enum ProviderError {
    /// The provided `NodeId` is not recognized by this provider.
    InvalidId,
    /// The identity provider backend is unavailable.
    ProviderUnavailable(String),
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProviderError::InvalidId => write!(f, "node ID is not recognized by this provider"),
            ProviderError::ProviderUnavailable(msg) => {
                write!(f, "identity provider unavailable: {msg}")
            }
        }
    }
}

impl std::error::Error for ProviderError {}
