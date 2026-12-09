use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};

use crate::application::ports::{UserRepository, UserRepositoryError};
use crate::domain::entities::User;
use crate::domain::value_objects::{EmailAddress, PasswordHash, PersonalName, UserId, Username};

#[derive(FromRow)]
struct UserRow {
    id: uuid::Uuid,
    email: String,
    username: String,
    password_hash: String,
    first_name: Option<String>,
    last_name: Option<String>,
    is_active: bool,
    is_verified: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<UserRow> for User {
    type Error = UserRepositoryError;

    fn try_from(row: UserRow) -> Result<Self, Self::Error> {
        let email = EmailAddress::new(row.email).map_err(|_| UserRepositoryError::Unexpected)?;

        let username = Username::new(row.username).map_err(|_| UserRepositoryError::Unexpected)?;

        let password_hash =
            PasswordHash::new(row.password_hash).map_err(|_| UserRepositoryError::Unexpected)?;

        let first_name = row
            .first_name
            .map(PersonalName::new)
            .transpose()
            .map_err(|_| UserRepositoryError::Unexpected)?;

        let last_name = row
            .last_name
            .map(PersonalName::new)
            .transpose()
            .map_err(|_| UserRepositoryError::Unexpected)?;

        Ok(User::from_persistence(
            UserId::new(row.id),
            email,
            username,
            password_hash,
            first_name,
            last_name,
            row.is_active,
            row.is_verified,
            row.created_at,
            row.updated_at,
        ))
    }
}

pub struct PgUserRepository {
    pool: PgPool,
}

impl PgUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn map_database_error(error: sqlx::Error) -> UserRepositoryError {
    if let sqlx::Error::Database(db_error) = &error {
        if db_error.code().as_deref() == Some("23505") {
            return match db_error.constraint() {
                Some("users_email_unique") => UserRepositoryError::EmailAlreadyExists,
                Some("users_username_unique") => UserRepositoryError::UsernameAlreadyExists,
                _ => UserRepositoryError::Persistence,
            };
        }
    }

    UserRepositoryError::Persistence
}

#[async_trait]
impl UserRepository for PgUserRepository {
    async fn save(&self, user: &User) -> Result<(), UserRepositoryError> {
        sqlx::query(
            r#"
            INSERT INTO users (
                id,
                email,
                username,
                password_hash,
                first_name,
                last_name,
                is_active,
                is_verified,
                created_at,
                updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            "#,
        )
        .bind(user.id().as_uuid())
        .bind(user.email().as_str())
        .bind(user.username().as_str())
        .bind(user.password_hash().as_str())
        .bind(user.first_name().map(PersonalName::as_str))
        .bind(user.last_name().map(PersonalName::as_str))
        .bind(user.is_active())
        .bind(user.is_verified())
        .bind(user.created_at())
        .bind(user.updated_at())
        .execute(&self.pool)
        .await
        .map_err(map_database_error)?;

        Ok(())
    }

    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, UserRepositoryError> {
        let row = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE id = $1")
            .bind(id.as_uuid())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_database_error)?;

        row.map(User::try_from).transpose()
    }

    async fn find_by_email(
        &self,
        email: &EmailAddress,
    ) -> Result<Option<User>, UserRepositoryError> {
        let row = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE email = $1")
            .bind(email.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_database_error)?;

        row.map(User::try_from).transpose()
    }

    async fn find_by_username(
        &self,
        username: &Username,
    ) -> Result<Option<User>, UserRepositoryError> {
        let row = sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE username = $1")
            .bind(username.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_database_error)?;

        row.map(User::try_from).transpose()
    }

    async fn update(&self, user: &User) -> Result<(), UserRepositoryError> {
        let result = sqlx::query(
            r#"
            UPDATE users
            SET
                email = $2,
                username = $3,
                password_hash = $4,
                first_name = $5,
                last_name = $6,
                is_active = $7,
                is_verified = $8,
                updated_at = $9
            WHERE id = $1
            "#,
        )
        .bind(user.id().as_uuid())
        .bind(user.email().as_str())
        .bind(user.username().as_str())
        .bind(user.password_hash().as_str())
        .bind(user.first_name().map(PersonalName::as_str))
        .bind(user.last_name().map(PersonalName::as_str))
        .bind(user.is_active())
        .bind(user.is_verified())
        .bind(user.updated_at())
        .execute(&self.pool)
        .await
        .map_err(map_database_error)?;

        if result.rows_affected() == 0 {
            return Err(UserRepositoryError::NotFound);
        }

        Ok(())
    }
}
