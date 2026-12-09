use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EmailAddress(String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EmailAddressError {
    #[error("Email address cannot be empty")]
    Empty,

    #[error("Email address exceeds 255 characters")]
    TooLong,

    #[error("Email address has an invalid format")]
    InvalidFormat,
}

impl EmailAddress {
    pub fn new(value: impl Into<String>) -> Result<Self, EmailAddressError> {
        let value = value.into();
        let value = value.trim();

        if value.is_empty() {
            return Err(EmailAddressError::Empty);
        }

        if value.chars().count() > 255 {
            return Err(EmailAddressError::TooLong);
        }

        let Some((local, domain)) = value.split_once('@') else {
            return Err(EmailAddressError::InvalidFormat);
        };

        if local.is_empty()
            || domain.is_empty()
            || domain.contains('@')
            || !domain.contains('.')
            || value.chars().any(char::is_whitespace)
        {
            return Err(EmailAddressError::InvalidFormat);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
