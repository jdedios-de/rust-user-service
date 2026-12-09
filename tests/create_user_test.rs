use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use user_service::application::ports::{
    PasswordHasher, PasswordHashingError, UserRepository, UserRepositoryError,
};
use user_service::application::use_cases::{CreateUser, CreateUserCommand, CreateUserError};
use user_service::domain::entities::User;
use user_service::domain::value_objects::{EmailAddress, UserId, Username};

#[derive(Default)]
struct InMemoryUserRepository {
    users: Mutex<Vec<User>>,
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn save(&self, user: &User) -> Result<(), UserRepositoryError> {
        self.users.lock().unwrap().push(user.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, UserRepositoryError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|user| user.id() == *id)
            .cloned())
    }

    async fn find_by_email(
        &self,
        email: &EmailAddress,
    ) -> Result<Option<User>, UserRepositoryError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|user| user.email() == email)
            .cloned())
    }

    async fn find_by_username(
        &self,
        username: &Username,
    ) -> Result<Option<User>, UserRepositoryError> {
        Ok(self
            .users
            .lock()
            .unwrap()
            .iter()
            .find(|user| user.username() == username)
            .cloned())
    }

    async fn update(&self, user: &User) -> Result<(), UserRepositoryError> {
        let mut users = self.users.lock().unwrap();

        let existing = users
            .iter_mut()
            .find(|existing| existing.id() == user.id())
            .ok_or(UserRepositoryError::NotFound)?;

        *existing = user.clone();
        Ok(())
    }
}

struct TestPasswordHasher;

#[async_trait]
impl PasswordHasher for TestPasswordHasher {
    async fn hash(&self, password: &str) -> Result<String, PasswordHashingError> {
        Ok(format!("test-hash-{password}"))
    }
    async fn verify(
        &self,
        password: &str,
        password_hash: &str,
    ) -> Result<bool, PasswordHashingError> {
        Ok(password_hash == format!("test-hash-{password}"))
    }
}

fn command(email: &str, username: &str) -> CreateUserCommand {
    CreateUserCommand {
        email: email.to_owned(),
        username: username.to_owned(),
        password: "TestPassword123!".to_owned(),
        first_name: Some("John".to_owned()),
        last_name: Some("Doe".to_owned()),
    }
}

fn create_use_case(repository: Arc<InMemoryUserRepository>) -> CreateUser {
    CreateUser::new(repository, Arc::new(TestPasswordHasher))
}

#[tokio::test]
async fn creates_user_successfully() {
    let repository = Arc::new(InMemoryUserRepository::default());
    let use_case = create_use_case(repository.clone());

    let result = use_case
        .execute(command("john@example.com", "johndoe"))
        .await;

    let user = result.expect("user should be created");

    assert_eq!(user.email().as_str(), "john@example.com");
    assert_eq!(user.username().as_str(), "johndoe");
    assert!(user.is_active());
    assert!(!user.is_verified());
    assert_eq!(user.password_hash().as_str(), "test-hash-TestPassword123!");

    assert_eq!(repository.users.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn rejects_duplicate_email() {
    let repository = Arc::new(InMemoryUserRepository::default());
    let use_case = create_use_case(repository.clone());

    use_case
        .execute(command("john@example.com", "johndoe"))
        .await
        .expect("first user should be created");

    let result = use_case
        .execute(command("john@example.com", "anotheruser"))
        .await;

    assert!(matches!(result, Err(CreateUserError::EmailAlreadyExists)));
}

#[tokio::test]
async fn rejects_duplicate_username() {
    let repository = Arc::new(InMemoryUserRepository::default());
    let use_case = create_use_case(repository.clone());

    use_case
        .execute(command("john@example.com", "johndoe"))
        .await
        .expect("first user should be created");

    let result = use_case
        .execute(command("jane@example.com", "johndoe"))
        .await;

    assert!(matches!(
        result,
        Err(CreateUserError::UsernameAlreadyExists)
    ));
}

#[tokio::test]
async fn rejects_invalid_email() {
    let repository = Arc::new(InMemoryUserRepository::default());
    let use_case = create_use_case(repository);

    let result = use_case.execute(command("invalid-email", "johndoe")).await;

    assert!(matches!(result, Err(CreateUserError::InvalidInput(_))));
}

struct FailingPasswordHasher;

#[async_trait]
impl PasswordHasher for FailingPasswordHasher {
    async fn hash(&self, _password: &str) -> Result<String, PasswordHashingError> {
        Err(PasswordHashingError::HashingFailed)
    }
    async fn verify(
        &self,
        _password: &str,
        _password_hash: &str,
    ) -> Result<bool, PasswordHashingError> {
        Err(PasswordHashingError::VerificationFailed)
    }
}

#[tokio::test]
async fn rejects_registration_when_password_hashing_fails() {
    let repository = Arc::new(InMemoryUserRepository::default());

    let use_case = CreateUser::new(repository.clone(), Arc::new(FailingPasswordHasher));

    let result = use_case
        .execute(command("john@example.com", "johndoe"))
        .await;

    assert!(matches!(
        result,
        Err(CreateUserError::PasswordHashingFailed)
    ));

    assert!(repository.users.lock().unwrap().is_empty());
}
