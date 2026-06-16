use std::env;

use actix_web::{App, HttpServer, web};
use dotenvy::dotenv;
use crate::{database::connect_db, handlers::{home::{health, home}, shortener}, state::AppState};

// use util::generate_short_code;

// use crate::handlers::database::connect_db;

mod handlers;
mod util;
mod database;
mod state;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let db_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    // let code = generate_short_code();
    // println!("code: {}", code);

    let pool = connect_db()
        .await
        .expect("Failed to connect to DB");

    sqlx::query("SELECT 1")
        .execute(&pool)
        .await.expect("Something went wrong with DB connection");

    println!("Connected to DB");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(
                AppState {
                    db: pool.clone()
                }
            ))
            .service(home)
            .service(health)
            .service(shortener::shorten)
            .service(shortener::get_links)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
