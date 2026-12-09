use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Username(String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UsernameError {
    #[error("Username cannot be empty")]
    Empty,

    #[error("Username must contain between 3 and 50 characters")]
    InvalidLength,

    #[error("Username contains invalid characters")]
    InvalidCharacters,
}

impl Username {
    pub fn new(value: impl Into<String>) -> Result<Self, UsernameError> {
        let value = value.into();
        let value = value.trim();

        if value.is_empty() {
            return Err(UsernameError::Empty);
        }

        let length = value.chars().count();

        if !(3..=50).contains(&length) {
            return Err(UsernameError::InvalidLength);
        }

        if !value
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err(UsernameError::InvalidCharacters);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
