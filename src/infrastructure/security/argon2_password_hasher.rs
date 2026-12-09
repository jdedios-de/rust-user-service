use argon2::{
    Argon2,
    password_hash::{
        PasswordHash, PasswordHasher as Argon2PasswordHasher, PasswordVerifier, SaltString,
        rand_core::OsRng,
    },
};

use async_trait::async_trait;

use crate::application::ports::{PasswordHasher, PasswordHashingError};

pub struct Argon2PasswordHasherAdapter;

#[async_trait]
impl PasswordHasher for Argon2PasswordHasherAdapter {
    async fn hash(&self, password: &str) -> Result<String, PasswordHashingError> {
        let argon2 = Argon2::default();
        let salt = SaltString::generate(&mut OsRng);

        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| PasswordHashingError::HashingFailed)?;

        Ok(password_hash.to_string())
    }

    async fn verify(
        &self,
        password: &str,
        password_hash: &str,
    ) -> Result<bool, PasswordHashingError> {
        let parsed_hash = PasswordHash::new(password_hash)
            .map_err(|_| PasswordHashingError::VerificationFailed)?;

        let argon2 = Argon2::default();

        match argon2.verify_password(password.as_bytes(), &parsed_hash) {
            Ok(()) => Ok(true),
            Err(argon2::password_hash::Error::Password) => Ok(false),
            Err(_) => Err(PasswordHashingError::VerificationFailed),
        }
    }
}
