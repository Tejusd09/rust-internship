use std::time::Instant;

use axum::{
    Json, Router,
    extract::Request,
    http::HeaderValue,
    middleware::{self, Next},
    response::Response,
    routing::get,
};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

async fn log_requests(request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let path = request.uri().path().to_string();
    println!("Request: {method} {path}");

    let started = Instant::now();
    let mut response = next.run(request).await;
    let elapsed_micros = started.elapsed().as_micros();

    println!(
        "Response: {method} {path} {} ({elapsed_micros} microseconds)",
        response.status()
    );
    if let Ok(value) = HeaderValue::from_str(&elapsed_micros.to_string()) {
        response.headers_mut().insert("x-response-time-us", value);
    }
    response
}

async fn add_api_header(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert("x-api-version", HeaderValue::from_static("1"));
    response
}

async fn home() -> Json<SuccessResponse<Message>> {
    success(Message { message: "Welcome" })
}

async fn employees() -> Json<SuccessResponse<Vec<&'static str>>> {
    success(vec!["Rahul", "Priya"])
}

fn build_router() -> Router {
    let api_routes = Router::new()
        .route("/employees", get(employees))
        .layer(middleware::from_fn(add_api_header));

    Router::new()
        .route("/", get(home))
        .nest("/api", api_routes)
        .layer(middleware::from_fn(log_requests))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3041";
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
    async fn logged_route_ok() {
        let request = Request::builder()
            .method("GET")
            .uri("/api/employees")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }
}
