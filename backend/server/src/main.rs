mod game;

use axum::{
    http::HeaderValue,
    routing::get,
    Json, // turns rust struct into json
    Router
};

use serde::Serialize;
use tower_http::cors::{Any, CorsLayer};

#[derive(Serialize)]
struct HealthResponse
{
    status:String,
    message:String
}

async fn health() -> Json<HealthResponse>
{
    Json(HealthResponse {
        status: "ok".to_string(),
        message: "Game server is running!".to_string()
    })
}

#[tokio::main] // starts async runtime
async fn main()
{
    let cors = CorsLayer::new()
        .allow_origin(HeaderValue::from_static("http://localhost:5173"))
        .allow_methods(Any)
        .allow_headers(Any); // Allows requests from local React app

    let app = Router::new() // Define http routes
        .route("/health", get(health)) // Notifies if server is running or not
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap(); // Opens local server port

    println!("Server running at http://localhost:3000");

    axum::serve(listener, app).await.unwrap();
}
