use sqlx::{SqlitePool, sqlite::{SqliteConnectOptions, SqlitePoolOptions}};

pub async fn connect_db() -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename("shortener.db")
        .create_if_missing(true);
    
    SqlitePoolOptions::new()
    .max_connections(5)
    .connect_with(options)
    .await
}