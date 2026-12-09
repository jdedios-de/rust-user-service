use rocket::{State, http::Status, serde::json::Json};

use crate::application::use_cases::{CreateUser, CreateUserCommand, CreateUserError};

use crate::presentation::http::{
    requests::CreateUserRequest,
    responses::{ApiErrorResponse, UserResponse},
};

#[rocket::post("/users", format = "json", data = "<request>")]
pub async fn create_user(
    request: Json<CreateUserRequest>,
    create_user: &State<CreateUser>,
) -> Result<(Status, Json<UserResponse>), (Status, Json<ApiErrorResponse>)> {
    let command = CreateUserCommand {
        email: request.email.clone(),
        username: request.username.clone(),
        password: request.password.clone(),
        first_name: request.first_name.clone(),
        last_name: request.last_name.clone(),
    };

    let user = create_user.execute(command).await.map_err(|error| {
        let (status, code, message) = match error {
            CreateUserError::InvalidInput(message) => {
                (Status::BadRequest, "INVALID_INPUT", message)
            }
            CreateUserError::EmailAlreadyExists => (
                Status::Conflict,
                "EMAIL_ALREADY_EXISTS",
                "Email address is already registered".to_owned(),
            ),
            CreateUserError::UsernameAlreadyExists => (
                Status::Conflict,
                "USERNAME_ALREADY_EXISTS",
                "Username is already taken".to_owned(),
            ),
            CreateUserError::PasswordHashingFailed | CreateUserError::RepositoryFailed => (
                Status::InternalServerError,
                "INTERNAL_SERVER_ERROR",
                "An unexpected error occurred".to_owned(),
            ),
        };

        (status, Json(ApiErrorResponse::new(code, &message)))
    })?;

    let response = UserResponse::from(&user);

    Ok((Status::Created, Json(response)))
}
