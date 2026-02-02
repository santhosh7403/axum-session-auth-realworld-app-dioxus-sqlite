//! Session-based authentication using axum-session-auth
//! This module defines the Session type and User authentication traits

use async_trait::async_trait;
use axum_session_auth::*;
use axum_session_sqlx::SessionSqlitePool;
// use axum_session::databases::
use sqlx::sqlite::SqlitePool;

// Type alias for our session
pub(crate) type Session =
    axum_session_auth::AuthSession<crate::models::User, i64, SessionSqlitePool, SqlitePool>;

#[async_trait]
impl Authentication<crate::models::User, i64, SqlitePool> for crate::models::User {
    async fn load_user(
        userid: i64,
        pool: Option<&SqlitePool>,
    ) -> Result<crate::models::User, anyhow::Error> {
        let db = pool.ok_or_else(|| anyhow::anyhow!("Database pool not available"))?;

        let user = sqlx::query_as!(
            crate::models::User,
            "SELECT id, username, email, bio, image, password, per_page_amount, theme_mode FROM users WHERE id = $1",
            userid
        )
        .fetch_one(db)
        .await?;

        Ok(user)
    }

    fn is_authenticated(&self) -> bool {
        // User is authenticated if they have an ID > 0
        self.id > 0
    }

    fn is_active(&self) -> bool {
        // All users are active in this app (could add an 'active' field later)
        self.id > 0
    }

    fn is_anonymous(&self) -> bool {
        // No anonymous users in this app
        false
    }
}

// We don't need permissions for this app yet, but we could implement HasPermission if needed
// #[async_trait]
// impl HasPermission<SqlitePool> for crate::models::User {
//     async fn has(&self, perm: &str, _pool: &Option<&SqlitePool>) -> bool {
//         false // No permissions implemented yet
//     }
// }
