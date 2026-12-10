use std::sync::Arc;

use rocket::{Build, Rocket};

use crate::infrastructure::persistence::postgres::{
    connection, migrations, user_repository::PgUserRepository,
};

use crate::application::ports::{PasswordHasher, UserRepository};
use crate::application::use_cases::CreateUser;
use crate::infrastructure::security::Argon2PasswordHasherAdapter;
use crate::presentation::http::routes;

pub async fn build() -> Result<Rocket<Build>, Box<dyn std::error::Error + Send + Sync>> {
    let database_url = std::env::var("DATABASE_URL")?;

    let pool = connection::connect(&database_url).await?;

    migrations::run(&pool).await?;

    let user_repository: Arc<dyn UserRepository> = Arc::new(PgUserRepository::new(pool));

    let password_hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2PasswordHasherAdapter);

    let create_user = CreateUser::new(user_repository, password_hasher);

    // Use Render's PORT when deployed; otherwise use 8001 locally.
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "8001".to_string())
        .parse()?;

    let figment = rocket::Config::figment()
        .merge(("address", "0.0.0.0"))
        .merge(("port", port));

    let rocket = rocket::custom(figment).manage(create_user).mount(
        "/",
        rocket::routes![routes::health::health, routes::users::create_user],
    );

    Ok(rocket)
}
