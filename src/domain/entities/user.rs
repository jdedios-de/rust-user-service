use chrono::{DateTime, Utc};

use crate::domain::value_objects::{EmailAddress, PasswordHash, PersonalName, UserId, Username};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    id: UserId,
    email: EmailAddress,
    username: Username,
    password_hash: PasswordHash,
    first_name: Option<PersonalName>,
    last_name: Option<PersonalName>,
    is_active: bool,
    is_verified: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl User {
    pub fn new(
        email: EmailAddress,
        username: Username,
        password_hash: PasswordHash,
        first_name: Option<PersonalName>,
        last_name: Option<PersonalName>,
    ) -> Self {
        let now = Utc::now();

        Self {
            id: UserId::generate(),
            email,
            username,
            password_hash,
            first_name,
            last_name,
            is_active: true,
            is_verified: false,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn id(&self) -> UserId {
        self.id
    }

    pub fn email(&self) -> &EmailAddress {
        &self.email
    }

    pub fn username(&self) -> &Username {
        &self.username
    }

    pub fn password_hash(&self) -> &PasswordHash {
        &self.password_hash
    }

    pub fn first_name(&self) -> Option<&PersonalName> {
        self.first_name.as_ref()
    }

    pub fn last_name(&self) -> Option<&PersonalName> {
        self.last_name.as_ref()
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn is_verified(&self) -> bool {
        self.is_verified
    }

    pub fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    pub fn updated_at(&self) -> DateTime<Utc> {
        self.updated_at
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
        self.updated_at = Utc::now();
    }

    pub fn activate(&mut self) {
        self.is_active = true;
        self.updated_at = Utc::now();
    }

    pub fn verify_email(&mut self) {
        self.is_verified = true;
        self.updated_at = Utc::now();
    }

    pub fn update_password(&mut self, password_hash: PasswordHash) {
        self.password_hash = password_hash;
        self.updated_at = Utc::now();
    }

    pub fn from_persistence(
        id: UserId,
        email: EmailAddress,
        username: Username,
        password_hash: PasswordHash,
        first_name: Option<PersonalName>,
        last_name: Option<PersonalName>,
        is_active: bool,
        is_verified: bool,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            email,
            username,
            password_hash,
            first_name,
            last_name,
            is_active,
            is_verified,
            created_at,
            updated_at,
        }
    }
}
