use actix_web::{App, HttpServer};
use handlers::{home::{health, home}, shortener};

use util::generate_short_code;

mod handlers;
mod util;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // let code = generate_short_code();
    // println!("code: {}", code);

    HttpServer::new(|| {
        App::new()
            .service(home)
            .service(health)
            .service(shortener::shorten)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
