use actix_web::{
    delete, get, post,
    web::{self, Data, Json, Path},
    App, HttpResponse, HttpServer, Responder,
};
use chrono::Utc;
use nanoid::nanoid;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::RwLock;

// ─────────────────────────────────────────────
//  Models
// ─────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortUrl {
    pub code: String,
    pub original_url: String,
    pub short_url: String,
    pub clicks: u64,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ShortenRequest {
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}

// ─────────────────────────────────────────────
//  App State
// ─────────────────────────────────────────────

pub struct AppState {
    pub urls: RwLock<HashMap<String, ShortUrl>>,
}

// ─────────────────────────────────────────────
//  Handlers
// ─────────────────────────────────────────────

/// GET /health
#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "service": "URL Shortener",
        "timestamp": Utc::now().to_rfc3339()
    }))
}

/// GET / — Welcome
#[get("/")]
async fn index() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "service": "🔗 URL Shortener API",
        "version": "1.0.0",
        "endpoints": {
            "POST /shorten": "Create a short URL",
            "GET /urls": "List all short URLs",
            "GET /{code}": "Redirect to original URL",
            "DELETE /urls/{code}": "Delete a short URL"
        }
    }))
}

/// POST /shorten — Create a short URL
#[post("/shorten")]
async fn shorten_url(
    state: Data<AppState>,
    body: Json<ShortenRequest>,
) -> impl Responder {
    let url = body.url.trim().to_string();

    if url.is_empty() {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            success: false,
            data: None,
            message: "URL cannot be empty".to_string(),
        });
    }

    if !url.starts_with("http://") && !url.starts_with("https://") {
        return HttpResponse::BadRequest().json(ApiResponse::<()> {
            success: false,
            data: None,
            message: "URL must start with http:// or https://".to_string(),
        });
    }

    let code = nanoid!(6);
    let short_url = format!("http://localhost:8080/{code}");

    let entry = ShortUrl {
        code: code.clone(),
        original_url: url,
        short_url,
        clicks: 0,
        created_at: Utc::now().to_rfc3339(),
    };

    let mut urls = state.urls.write().unwrap();
    urls.insert(code, entry.clone());

    HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(entry),
        message: "Short URL created successfully".to_string(),
    })
}

/// GET /urls — List all URLs
#[get("/urls")]
async fn list_urls(state: Data<AppState>) -> impl Responder {
    let urls = state.urls.read().unwrap();
    let list: Vec<ShortUrl> = urls.values().cloned().collect();
    let count = list.len();

    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(list),
        message: format!("{count} URLs found"),
    })
}

/// GET /{code} — Redirect to original URL
#[get("/{code}")]
async fn redirect(
    state: Data<AppState>,
    code: Path<String>,
) -> impl Responder {
    let mut urls = state.urls.write().unwrap();

    match urls.get_mut(code.as_str()) {
        Some(entry) => {
            entry.clicks += 1;
            let target = entry.original_url.clone();
            HttpResponse::Found()
                .append_header(("Location", target))
                .finish()
        }
        None => HttpResponse::NotFound().json(ApiResponse::<()> {
            success: false,
            data: None,
            message: format!("Short URL '{}' not found", code),
        }),
    }
}

/// DELETE /urls/{code} — Delete a short URL
#[delete("/urls/{code}")]
async fn delete_url(
    state: Data<AppState>,
    code: Path<String>,
) -> impl Responder {
    let mut urls = state.urls.write().unwrap();

    if urls.remove(code.as_str()).is_some() {
        HttpResponse::Ok().json(ApiResponse::<()> {
            success: true,
            data: None,
            message: format!("Short URL '{}' deleted", code),
        })
    } else {
        HttpResponse::NotFound().json(ApiResponse::<()> {
            success: false,
            data: None,
            message: format!("Short URL '{}' not found", code),
        })
    }
}

// ─────────────────────────────────────────────
//  Main
// ─────────────────────────────────────────────

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let state = Data::new(AppState {
        urls: RwLock::new(HashMap::new()),
    });

    println!("🚀 URL Shortener running at http://0.0.0.0:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(health)
            .service(index)
            .service(shorten_url)
            .service(list_urls)
            .service(redirect)
            .service(delete_url)
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
