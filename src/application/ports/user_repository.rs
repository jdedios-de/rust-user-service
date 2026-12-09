use async_trait::async_trait;
use thiserror::Error;

use crate::domain::entities::User;
use crate::domain::value_objects::{EmailAddress, UserId, Username};

#[derive(Debug, Error)]
pub enum UserRepositoryError {
    #[error("Email address already exists")]
    EmailAlreadyExists,

    #[error("Username already exists")]
    UsernameAlreadyExists,

    #[error("User not found")]
    NotFound,

    #[error("Database operation failed")]
    Persistence,

    #[error("Unexpected repository error")]
    Unexpected,
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn save(&self, user: &User) -> Result<(), UserRepositoryError>;

    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, UserRepositoryError>;

    async fn find_by_email(
        &self,
        email: &EmailAddress,
    ) -> Result<Option<User>, UserRepositoryError>;

    async fn find_by_username(
        &self,
        username: &Username,
    ) -> Result<Option<User>, UserRepositoryError>;

    async fn update(&self, user: &User) -> Result<(), UserRepositoryError>;
}
