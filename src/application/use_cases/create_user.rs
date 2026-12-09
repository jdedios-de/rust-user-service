use std::sync::Arc;

use thiserror::Error;

use crate::application::ports::{
    PasswordHasher, PasswordHashingError, UserRepository, UserRepositoryError,
};

use crate::domain::entities::User;

use crate::domain::value_objects::{EmailAddress, PasswordHash, PersonalName, Username};

#[derive(Debug)]
pub struct CreateUserCommand {
    pub email: String,
    pub username: String,
    pub password: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

#[derive(Debug, Error)]
pub enum CreateUserError {
    #[error("Email address already registered")]
    EmailAlreadyExists,

    #[error("Username already registered")]
    UsernameAlreadyExists,

    #[error("Password hashing failed")]
    PasswordHashingFailed,

    #[error("Repository operation failed")]
    RepositoryFailed,

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

impl From<PasswordHashingError> for CreateUserError {
    fn from(_: PasswordHashingError) -> Self {
        Self::PasswordHashingFailed
    }
}

impl From<UserRepositoryError> for CreateUserError {
    fn from(error: UserRepositoryError) -> Self {
        match error {
            UserRepositoryError::EmailAlreadyExists => Self::EmailAlreadyExists,
            UserRepositoryError::UsernameAlreadyExists => Self::UsernameAlreadyExists,
            UserRepositoryError::NotFound
            | UserRepositoryError::Persistence
            | UserRepositoryError::Unexpected => Self::RepositoryFailed,
        }
    }
}

pub struct CreateUser {
    user_repository: Arc<dyn UserRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
}

impl CreateUser {
    pub fn new(
        user_repository: Arc<dyn UserRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
    ) -> Self {
        Self {
            user_repository,
            password_hasher,
        }
    }

    pub async fn execute(&self, command: CreateUserCommand) -> Result<User, CreateUserError> {
        let email = EmailAddress::new(command.email)
            .map_err(|error| CreateUserError::InvalidInput(error.to_string()))?;

        let username = Username::new(command.username)
            .map_err(|error| CreateUserError::InvalidInput(error.to_string()))?;

        let first_name = command
            .first_name
            .map(PersonalName::new)
            .transpose()
            .map_err(|error| CreateUserError::InvalidInput(error.to_string()))?;

        let last_name = command
            .last_name
            .map(PersonalName::new)
            .transpose()
            .map_err(|error| CreateUserError::InvalidInput(error.to_string()))?;

        if self.user_repository.find_by_email(&email).await?.is_some() {
            return Err(CreateUserError::EmailAlreadyExists);
        }

        if self
            .user_repository
            .find_by_username(&username)
            .await?
            .is_some()
        {
            return Err(CreateUserError::UsernameAlreadyExists);
        }

        let password_hash = self.password_hasher.hash(&command.password).await?;

        let password_hash = PasswordHash::new(password_hash)
            .map_err(|error| CreateUserError::InvalidInput(error.to_string()))?;

        let user = User::new(email, username, password_hash, first_name, last_name);

        self.user_repository.save(&user).await?;

        Ok(user)
    }
}
