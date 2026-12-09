use std::env;

use user_service::domain::{
    entities::User,
    value_objects::{email_address::EmailAddress, password_hash::PasswordHash, username::Username},
};

use user_service::application::ports::{UserRepository, UserRepositoryError};

use user_service::infrastructure::persistence::postgres::{
    connection, migrations, user_repository::PgUserRepository,
};

async fn setup() -> (sqlx::PgPool, PgUserRepository) {
    dotenvy::dotenv().ok();

    let database_url = env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be configured");

    let pool = connection::connect(&database_url)
        .await
        .expect("Failed to connect to test database");

    migrations::run(&pool)
        .await
        .expect("Failed to run test database migrations");

    let repository = PgUserRepository::new(pool.clone());

    (pool, repository)
}

fn create_user(email: String, username: String) -> User {
    User::new(
        EmailAddress::new(email).unwrap(),
        Username::new(username).unwrap(),
        PasswordHash::new("test-password-hash").unwrap(),
        None,
        None,
    )
}

#[tokio::test]
async fn postgres_rejects_duplicate_email() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();
    let email = format!("duplicate-{unique}@example.com");

    let first_user = create_user(email.clone(), format!("user-one-{unique}"));

    let second_user = create_user(email.clone(), format!("user-two-{unique}"));

    repository.save(&first_user).await.unwrap();

    let result = repository.save(&second_user).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE email = $1")
        .bind(&email)
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test user");

    assert!(matches!(
        result,
        Err(UserRepositoryError::EmailAlreadyExists)
    ));
}

#[tokio::test]
async fn postgres_rejects_duplicate_username() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();
    let username = format!("duplicate-{unique}");

    let first_user = create_user(format!("first-{unique}@example.com"), username.clone());

    let second_user = create_user(format!("second-{unique}@example.com"), username.clone());

    repository.save(&first_user).await.unwrap();

    let result = repository.save(&second_user).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE username = $1")
        .bind(&username)
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test user");

    assert!(matches!(
        result,
        Err(UserRepositoryError::UsernameAlreadyExists)
    ));
}

#[tokio::test]
async fn postgres_finds_user_by_id() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();

    let email = format!("find-{unique}@example.com");
    let username = format!("find-user-{unique}");

    let user = create_user(email.clone(), username.clone());
    let user_id = user.id();

    repository.save(&user).await.unwrap();

    let result = repository.find_by_id(&user_id).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id.as_uuid())
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test user");

    let found_user = result
        .expect("Repository lookup failed")
        .expect("User should exist");

    assert_eq!(found_user.id(), user_id);
    assert_eq!(found_user.email().as_str(), email);
    assert_eq!(found_user.username().as_str(), username);
    assert!(found_user.is_active());
    assert!(!found_user.is_verified());
}

#[tokio::test]
async fn postgres_returns_none_when_user_id_does_not_exist() {
    let (_pool, repository) = setup().await;

    let user_id = user_service::domain::value_objects::user_id::UserId::generate();

    let result = repository.find_by_id(&user_id).await;

    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn postgres_finds_user_by_email() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();
    let email = format!("find-{unique}@example.com");
    let username = format!("find-user-{unique}");

    let user = create_user(email.clone(), username);
    repository.save(&user).await.unwrap();

    let email_address = EmailAddress::new(email.clone()).unwrap();
    let result = repository.find_by_email(&email_address).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE email = $1")
        .bind(&email)
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test user");

    let found_user = result
        .expect("Repository lookup failed")
        .expect("User should exist");

    assert_eq!(found_user.id(), user.id());
    assert_eq!(found_user.email().as_str(), email);
}

#[tokio::test]
async fn postgres_returns_none_when_email_does_not_exist() {
    let (_pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();
    let email = EmailAddress::new(format!("missing-{unique}@example.com")).unwrap();

    let result = repository.find_by_email(&email).await;

    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn postgres_finds_user_by_username() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();
    let email = format!("find-{unique}@example.com");
    let username = format!("find-user-{unique}");

    let user = create_user(email, username.clone());
    repository.save(&user).await.unwrap();

    let username_value = Username::new(username.clone()).unwrap();
    let result = repository.find_by_username(&username_value).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE username = $1")
        .bind(&username)
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test user");

    let found_user = result
        .expect("Repository lookup failed")
        .expect("User should exist");

    assert_eq!(found_user.id(), user.id());
    assert_eq!(found_user.username().as_str(), username);
}

#[tokio::test]
async fn postgres_returns_none_when_username_does_not_exist() {
    let (_pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();
    let username = Username::new(format!("missing-{unique}")).unwrap();

    let result = repository.find_by_username(&username).await;

    assert!(result.is_ok());
    assert!(result.unwrap().is_none());
}

#[tokio::test]
async fn postgres_updates_existing_user() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();
    let email = format!("update-{unique}@example.com");
    let username = format!("update-user-{unique}");

    let mut user = create_user(email.clone(), username);

    let user_id = user.id();

    // First persist the original user.
    repository.save(&user).await.unwrap();

    // Now modify the user.
    user.deactivate();

    user.verify_email();

    let updated_password_hash = "updated-test-password-hash".to_string();

    user.update_password(PasswordHash::new(updated_password_hash.clone()).unwrap());

    let update_result = repository.update(&user).await;

    let lookup_result = repository.find_by_id(&user_id).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id.as_uuid())
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test user");

    update_result.expect("User update failed");

    let updated_user = lookup_result
        .expect("Repository lookup failed")
        .expect("Updated user should exist");

    assert_eq!(updated_user.id(), user_id);
    assert!(!updated_user.is_active());
    assert!(updated_user.is_verified());

    assert_eq!(updated_user.password_hash().as_str(), updated_password_hash);
}

#[tokio::test]
async fn postgres_returns_not_found_when_updating_nonexistent_user() {
    let (_pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4().to_string();

    let user = create_user(
        format!("missing-{unique}@example.com"),
        format!("missing-user-{unique}"),
    );

    let result = repository.update(&user).await;

    assert!(matches!(result, Err(UserRepositoryError::NotFound)));
}

#[tokio::test]
async fn postgres_rejects_duplicate_email_when_updating_user() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4();

    let first_email = EmailAddress::new(format!("first-{unique}@example.com")).unwrap();
    let first_username = Username::new(format!("first-user-{unique}")).unwrap();

    let second_email = EmailAddress::new(format!("second-{unique}@example.com")).unwrap();
    let second_username = Username::new(format!("second-user-{unique}")).unwrap();

    let first_user = User::new(
        first_email.clone(),
        first_username,
        PasswordHash::new("test-password-hash").unwrap(),
        None,
        None,
    );

    let second_user = User::new(
        second_email,
        second_username,
        PasswordHash::new("test-password-hash").unwrap(),
        None,
        None,
    );

    repository.save(&first_user).await.unwrap();
    repository.save(&second_user).await.unwrap();

    let updated_user = User::from_persistence(
        second_user.id(),
        first_email,
        second_user.username().clone(),
        second_user.password_hash().clone(),
        second_user.first_name().cloned(),
        second_user.last_name().cloned(),
        second_user.is_active(),
        second_user.is_verified(),
        second_user.created_at(),
        second_user.updated_at(),
    );

    let result = repository.update(&updated_user).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE id = $1 OR id = $2")
        .bind(first_user.id().as_uuid())
        .bind(second_user.id().as_uuid())
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test users");

    assert!(matches!(
        result,
        Err(UserRepositoryError::EmailAlreadyExists)
    ));
}

#[tokio::test]
async fn postgres_rejects_duplicate_username_when_updating_user() {
    let (pool, repository) = setup().await;

    let unique = uuid::Uuid::new_v4();

    let first_email = EmailAddress::new(format!("first-{unique}@example.com")).unwrap();
    let first_username = Username::new(format!("first-user-{unique}")).unwrap();

    let second_email = EmailAddress::new(format!("second-{unique}@example.com")).unwrap();
    let second_username = Username::new(format!("second-user-{unique}")).unwrap();

    let first_user = create_user(
        first_email.as_str().to_string(),
        first_username.as_str().to_string(),
    );

    let second_user = create_user(
        second_email.as_str().to_string(),
        second_username.as_str().to_string(),
    );

    repository.save(&first_user).await.unwrap();
    repository.save(&second_user).await.unwrap();

    let updated_user = User::from_persistence(
        second_user.id(),
        second_user.email().clone(),
        first_username,
        second_user.password_hash().clone(),
        second_user.first_name().cloned(),
        second_user.last_name().cloned(),
        second_user.is_active(),
        second_user.is_verified(),
        second_user.created_at(),
        second_user.updated_at(),
    );

    let result = repository.update(&updated_user).await;

    let cleanup = sqlx::query("DELETE FROM users WHERE id = $1 OR id = $2")
        .bind(first_user.id().as_uuid())
        .bind(second_user.id().as_uuid())
        .execute(&pool)
        .await;

    assert!(cleanup.is_ok(), "Failed to clean up test users");

    assert!(matches!(
        result,
        Err(UserRepositoryError::UsernameAlreadyExists)
    ));
}
