use actix_web::{App, HttpServer};
use handlers::home::{health, home};

mod handlers;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(home)
            .service(health)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
