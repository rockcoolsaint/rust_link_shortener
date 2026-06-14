use actix_web::{HttpResponse, Responder, post, web};
use serde::{Deserialize, Serialize};

use crate::util::generate_short_code;

#[derive(Debug, Deserialize)]
pub struct ShortenRequest {
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct ShortenResponse {
    pub url: String,
    pub short_code: String,
}

#[post("/shorten")]
pub async fn shorten(
    payload: web::Json<ShortenRequest>,
) -> impl Responder {
    let short_code = generate_short_code();

    HttpResponse::Ok().json(ShortenResponse {
        url: payload.url.clone(),
        short_code,
    })
}
