#[cfg(feature = "server")]
use argon2::{password_hash::PasswordVerifier, Argon2};
use dioxus::prelude::*;

#[derive(serde::Deserialize, Clone, serde::Serialize)]
pub enum SignupResponse {
    ValidationError(String),
    CreateUserError(String),
    Success,
}

#[cfg(feature = "server")]
pub fn validate_signup(
    username: String,
    email: String,
    password: String,
) -> Result<crate::models::User, String> {
    crate::models::User::default()
        .set_username(username)?
        .set_password(password)?
        .set_email(email)
}

#[post("/api/signup_action")]
pub async fn signup_action(
    username: String,
    email: String,
    password: String,
) -> Result<SignupResponse, ServerFnError> {
    match validate_signup(username.clone(), email, password.clone()) {
        Ok(user) => match user.insert().await {
            Ok(_) => Ok(SignupResponse::Success),
            Err(x) => {
                let x = x.to_string();
                Ok(if x.contains("UNIQUE constraint failed: Users.email") {
                    SignupResponse::CreateUserError("Duplicated email".to_string())
                } else if x.contains("UNIQUE constraint failed: Users.username") {
                    SignupResponse::CreateUserError("Duplicated user".to_string())
                } else {
                    tracing::error!("error from DB: {}", x);
                    SignupResponse::CreateUserError(
                        "There is some problem in user creation, check log".to_string(),
                    )
                })
            }
        },
        Err(x) => Ok(SignupResponse::ValidationError(x)),
    }
}

#[post("/api/update_per_page_amount", auth: crate::auth::Session)]
pub async fn update_per_page_amount(amount: u32) -> Result<(), ServerFnError> {
    let Some(user) = auth.current_user.clone() else {
        return Err(ServerFnError::new("not logged in"));
    };

    crate::models::User::get(user.username)
        .await
        .map_err(|e| {
            tracing::error!("Failed to get user: {}", e);
            ServerFnError::new("failed to get user")
        })?
        .set_per_page_amount(amount as i64)
        .update_per_page_amount()
        .await
        .map_err(|e| {
            tracing::error!("Failed to update preference: {}", e);
            ServerFnError::new("failed to update preference")
        })?;

    // Clear the session cache to reload and reflect latest
    auth.cache_clear_user(user.id);
    Ok(())
}

#[post("/api/update_theme_mode", auth: crate::auth::Session)]
pub async fn update_theme_mode(theme: String) -> Result<(), ServerFnError> {
    let Some(user) = auth.current_user.clone() else {
        return Err(ServerFnError::new("not logged in"));
    };

    crate::models::User::get(user.username)
        .await
        .map_err(|e| {
            tracing::error!("Failed to get user: {}", e);
            ServerFnError::new("failed to get user")
        })?
        .set_theme_mode(theme)
        .update_theme_mode()
        .await
        .map_err(|e| {
            tracing::error!("Failed to update theme preference: {}", e);
            ServerFnError::new("failed to update theme preference")
        })?;

    // Clear the session cache to reload and reflect latest
    auth.cache_clear_user(user.id);
    Ok(())
}

#[post("/api/logout", auth: crate::auth::Session)]
pub async fn logout() -> Result<()> {
    auth.logout_user();
    Ok(())
}

#[post("/api/login", auth: crate::auth::Session)]
pub async fn login(username: String, password: String) -> ServerFnResult<()> {
    let hash_pass_row = match sqlx::query!("SELECT password FROM Users where username=$1", username)
        .fetch_one(crate::database::server::get_db())
        .await
    {
        Ok(row) => row,
        Err(err) => {
            tracing::error!("DB err: {}", err);
            return Err(ServerFnError::ServerError {
                message: "Invalid username or password".to_string(),
                code: 401,
                details: serde_json::json!("Invalid username or password").into(),
            });
        }
    };

    let parsed_hash = match argon2::password_hash::PasswordHash::new(&hash_pass_row.password) {
        Ok(hash) => hash,
        Err(err) => {
            tracing::error!("Failed to hash password: {}", err);
            return Err(ServerFnError::new(
                "Unexpected error occured while login, please try later",
            ));
        }
    };

    let argon2 = Argon2::default();
    if argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
    {
        // Get the user with ID to log them in
        let user = crate::models::User::get(username).await.map_err(|e| {
            tracing::error!("Failed to get user after password verify: {}", e);
            ServerFnError::new("Login failed")
        })?;

        // Clear the session cache to reload and reflect latest
        // Since two user preference items like page_amount and dark mode does this immediately, hence redundant
        // auth.cache_clear_user(user.id);

        // set this (auth.session.set_store(true)) if you are
        // using SessionMode OptIn|Manual
        // auth.session.set_store(true);
        auth.login_user(user.id);
        tracing::debug!("current_user id is: {}", user.id);
        Ok(())
    } else {
        Err(ServerFnError::ServerError {
            message: "Invalid username or password".to_string(),
            code: 401,
            details: serde_json::json!("Invalid username or password").into(),
        })
    }
}

#[tracing::instrument]
#[post("/api/current_user", auth: crate::auth::Session)]
pub async fn current_user() -> Result<Option<crate::models::User>, ServerFnError> {
    Ok(auth.current_user.clone())
}
