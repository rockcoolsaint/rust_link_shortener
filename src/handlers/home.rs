use actix_web::{HttpResponse, Responder, get};

#[get("/")]
pub async fn home() -> impl Responder {
    HttpResponse::Ok().body("Welcome to the link shortener App")
}

#[get("/health")]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().body("link shortener health is stable")
}