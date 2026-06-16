use actix_web::{HttpResponse, Responder, get, post, web};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

use crate::{state::AppState, util::generate_short_code};

#[derive(Debug, Deserialize)]
pub struct ShortenRequest {
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct ShortenResponse {
    pub url: String,
    pub short_code: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct Link {
    pub id: i64,
    pub original_url: String,
    pub short_code: String,
    pub created_at: String,
}

#[post("/shorten")]
pub async fn shorten(
    app_state: web::Data<AppState>,
    payload: web::Json<ShortenRequest>,
) -> impl Responder {
    let short_code = loop {
        let code = generate_short_code();

        let result = sqlx::query(
            r#"
            INSERT INTO links (original_url, short_code)
            VALUES (?, ?)
            "#
        )
        .bind(&payload.url)
        .bind(&code)
        .execute(&app_state.db)
        .await;

        match result {
            Ok(_) => break code,

            Err(sqlx::Error::Database(db_err))
                if db_err.is_unique_violation() =>
            {
                continue;
            }

            Err(e) => {
                eprintln!("Database error: {e}");

                return HttpResponse::InternalServerError()
                    .body("Failed to shorten URL");
            }
        }
    };

    HttpResponse::Ok().json(ShortenResponse {
        url: payload.url.clone(),
        short_code,
    })
}
#[get("/links")]
pub async fn get_links(
    app_state: web::Data<AppState>
) -> impl Responder {
    let result = sqlx::query_as::<_, Link>(
        r#"
        SELECT
            id,
            original_url,
            short_code,
            created_at
        FROM links
        ORDER BY id DESC
        "#
    )
    .fetch_all(&app_state.db)
    .await;

    match result {
        Ok(links) => HttpResponse::Ok().json(links),

        Err(e) => {
            eprintln!("Database error: {e}");

            HttpResponse::InternalServerError()
                .body("Failed to fetch links")
        }
    }
}