#[cfg(feature = "server")]
pub mod server {
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    use sqlx::ConnectOptions;
    use std::str::FromStr;

    use tracing::log::LevelFilter;
    static DB: std::sync::OnceLock<sqlx::SqlitePool> = std::sync::OnceLock::new();

    async fn create_pool() -> sqlx::SqlitePool {
        let database_url =
            std::env::var("DATABASE_URL").expect("no database url found in ENV vars");

        let options = SqliteConnectOptions::from_str(&database_url)
            .expect("invalid database url")
            .create_if_missing(true);
        // .log_statements(LevelFilter::Info);
        let pool = SqlitePoolOptions::new()
            .max_connections(8)
            .connect_with(options)
            .await
            .expect("could not connect to database");

        pool
    }

    pub async fn init_db() -> Result<(), ()> {
        DB.set(create_pool().await).map_err(|_| ())
    }

    pub fn get_db() -> &'static sqlx::SqlitePool {
        DB.get().expect("database initializing had issues")
    }
}
