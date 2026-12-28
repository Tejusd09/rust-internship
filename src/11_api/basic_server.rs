use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

async fn root() -> &'static str {
    "Rust API server is running successfully"
}

async fn health() -> Json<SuccessResponse<Message>> {
    Json(SuccessResponse {
        data: Message {
            message: "Server is healthy",
        },
    })
}

fn build_router() -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3010";
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Could not bind the server address");
    println!("Server running at http://{address}");
    axum::serve(listener, build_router())
        .await
        .expect("Server stopped unexpectedly");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request, http::StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_route_returns_ok() {
        let request = Request::get("/health").body(Body::empty()).unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}
