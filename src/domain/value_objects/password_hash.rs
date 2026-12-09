use std::fmt;

use thiserror::Error;

#[derive(Clone, PartialEq, Eq)]
pub struct PasswordHash(String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PasswordHashError {
    #[error("Password hash cannot be empty")]
    Empty,
}

impl PasswordHash {
    pub fn new(value: impl Into<String>) -> Result<Self, PasswordHashError> {
        let value = value.into();

        if value.trim().is_empty() {
            return Err(PasswordHashError::Empty);
        }

        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// Never expose the actual hash through Debug.
impl fmt::Debug for PasswordHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PasswordHash").field(&"[REDACTED]").finish()
    }
}
