use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PersonalName(String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PersonalNameError {
    #[error("Name cannot be empty")]
    Empty,

    #[error("Name exceeds 100 characters")]
    TooLong,
}

impl PersonalName {
    pub fn new(value: impl Into<String>) -> Result<Self, PersonalNameError> {
        let value = value.into();
        let value = value.trim();

        if value.is_empty() {
            return Err(PersonalNameError::Empty);
        }

        if value.chars().count() > 100 {
            return Err(PersonalNameError::TooLong);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
