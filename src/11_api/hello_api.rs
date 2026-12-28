use axum::{Json, Router, extract::Path, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

#[derive(Serialize)]
struct Greeting {
    message: String,
}

async fn hello() -> Json<SuccessResponse<Greeting>> {
    success(Greeting {
        message: "Hello from the Rust API".to_string(),
    })
}

async fn hello_name(Path(name): Path<String>) -> Json<SuccessResponse<Greeting>> {
    success(Greeting {
        message: format!("Hello, {name}!"),
    })
}

fn build_router() -> Router {
    Router::new()
        .route("/hello", get(hello))
        .route("/hello/{name}", get(hello_name))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3030";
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
    async fn hello_returns_ok() {
        let request = Request::builder()
            .method("GET")
            .uri("/hello")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }
}
