use chrono::{DateTime, Utc};
use rocket::serde::Serialize;

use crate::domain::entities::User;

#[derive(Debug, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub is_active: bool,
    pub is_verified: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&User> for UserResponse {
    fn from(user: &User) -> Self {
        Self {
            id: user.id().as_uuid().to_string(),
            email: user.email().as_str().to_owned(),
            username: user.username().as_str().to_owned(),
            first_name: user.first_name().map(|name| name.as_str().to_owned()),
            last_name: user.last_name().map(|name| name.as_str().to_owned()),
            is_active: user.is_active(),
            is_verified: user.is_verified(),
            created_at: user.created_at(),
            updated_at: user.updated_at(),
        }
    }
}
