use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> Json<SuccessResponse<Health>> {
    success(Health { status: "healthy" })
}

fn build_router() -> Router {
    Router::new().route("/health", get(health))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3047";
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
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn health_is_ok() {
        let request = Request::builder()
            .method("GET")
            .uri("/health")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }
}
