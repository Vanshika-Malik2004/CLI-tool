use std::net::SocketAddr;

use axum::{
    extract::State,
    http::StatusCode,
    routing::post,
    Json, Router,
};
use reqwest::Client;
use tokio::net::TcpListener;

use hello::{
    clean_text,
    models::{
        ProcessRequest,
        ProcessResponse,
        ScrapeRequest,
        ScrapeResponse,
        SummarizeRequest,
        SummarizeResponse,
    },
    scrape_url,
    summarize_text,
};

#[derive(Clone)]
struct AppState {
    http_client: Client,
}

#[tokio::main]
async fn main() {
    // Load .env (for OPENAI_API_KEY)
    dotenvy::dotenv().ok();

    // Shared HTTP client
    let state = AppState {
        http_client: Client::new(),
    };

    // Build the router
    let app = Router::new()
        .route("/process", post(process_handler))
        .route("/scrape", post(scrape_handler))
        .route("/summarize", post(summarize_handler))
        .with_state(state);

    // Bind address on a different port, e.g. 3000
    let addr: SocketAddr = "127.0.0.1:3000".parse().unwrap();

    let listener = match TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Failed to bind to {}: {}", addr, e);
            return;
        }
    };

    println!("Server listening on http://{}", addr);
    if let Err(e) = axum::serve(listener, app).await {
    eprintln!("Server error: {e}");
}
}

// POST /process
async fn process_handler(
    Json(req): Json<ProcessRequest>,
) -> Json<ProcessResponse> {
    let cleaned = clean_text(&req.text);
    Json(ProcessResponse {
        processed_text: cleaned,
    })
}

// POST /summarize
async fn summarize_handler(
    Json(req): Json<SummarizeRequest>,
) -> Result<Json<SummarizeResponse>, StatusCode> {
    match summarize_text(&req.text).await {
        Ok(summary) => Ok(Json(SummarizeResponse { summary })),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

// POST /scrape
async fn scrape_handler(
    State(state): State<AppState>,
    Json(req): Json<ScrapeRequest>,
) -> Result<Json<ScrapeResponse>, StatusCode> {
    match scrape_url(&state.http_client, &req.url).await {
        Ok(result) => {
            // Optional summarization
            let summary = if req.summarize {
                match summarize_text(&result.text).await {
                    Ok(s) => Some(s),
                    Err(_) => None,
                }
            } else {
                None
            };

            Ok(Json(ScrapeResponse {
                url: result.url,
                raw_html: result.raw_html,
                text: result.text,
                summary,
            }))
        }
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
