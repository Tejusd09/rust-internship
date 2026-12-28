use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: ErrorBody,
}

#[derive(Serialize)]
struct ErrorBody {
    message: String,
}

fn success<T: Serialize>(status: StatusCode, data: T) -> Response {
    (status, Json(SuccessResponse { data })).into_response()
}

fn failure(status: StatusCode, message: &str) -> Response {
    let body = ErrorResponse {
        error: ErrorBody {
            message: message.to_string(),
        },
    };
    (status, Json(body)).into_response()
}

#[derive(Clone, Serialize)]
struct Item {
    id: u32,
    name: String,
    quantity: i32,
}

#[derive(Deserialize)]
struct NewItem {
    name: String,
    quantity: i32,
}

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

type ItemStore = Arc<Mutex<Vec<Item>>>;

async fn ok_example() -> Response {
    success(
        StatusCode::OK,
        Message {
            message: "Request successful",
        },
    )
}

async fn create_item(
    State(store): State<ItemStore>,
    payload: Result<Json<NewItem>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request body");
    };
    if input.quantity < 0 {
        return failure(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Quantity cannot be negative",
        );
    }

    let Ok(mut items) = store.lock() else {
        return failure(StatusCode::INTERNAL_SERVER_ERROR, "Storage is unavailable");
    };
    if items.iter().any(|item| item.name == input.name) {
        return failure(StatusCode::CONFLICT, "Item already exists");
    }

    let id = items.iter().map(|item| item.id).max().unwrap_or(0) + 1;
    let item = Item {
        id,
        name: input.name,
        quantity: input.quantity,
    };
    items.push(item.clone());
    success(StatusCode::CREATED, item)
}

async fn find_item(State(store): State<ItemStore>, Path(id): Path<u32>) -> Response {
    if id == 0 {
        return failure(StatusCode::BAD_REQUEST, "Invalid item ID");
    }
    let Ok(items) = store.lock() else {
        return failure(StatusCode::INTERNAL_SERVER_ERROR, "Storage is unavailable");
    };
    match items.iter().find(|item| item.id == id) {
        Some(item) => success(StatusCode::OK, item.clone()),
        None => failure(StatusCode::NOT_FOUND, "Item not found"),
    }
}

async fn delete_item(State(store): State<ItemStore>, Path(id): Path<u32>) -> Response {
    let Ok(mut items) = store.lock() else {
        return failure(StatusCode::INTERNAL_SERVER_ERROR, "Storage is unavailable");
    };
    match items.iter().position(|item| item.id == id) {
        Some(index) => {
            items.remove(index);
            StatusCode::NO_CONTENT.into_response()
        }
        None => failure(StatusCode::NOT_FOUND, "Item not found"),
    }
}

fn load_report() -> Result<Message, &'static str> {
    Err("Report service is unavailable")
}

async fn report() -> Response {
    match load_report() {
        Ok(message) => success(StatusCode::OK, message),
        Err(message) => failure(StatusCode::INTERNAL_SERVER_ERROR, message),
    }
}

async fn not_found() -> Response {
    failure(StatusCode::NOT_FOUND, "Route not found")
}

fn build_router() -> Router {
    let store: ItemStore = Arc::new(Mutex::new(vec![Item {
        id: 1,
        name: "Keyboard".to_string(),
        quantity: 5,
    }]));
    Router::new()
        .route("/ok", get(ok_example))
        .route("/items", axum::routing::post(create_item))
        .route("/items/{id}", get(find_item).delete(delete_item))
        .route("/report", get(report))
        .fallback(not_found)
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3015";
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
    async fn ok() {
        let request = Request::builder()
            .method("GET")
            .uri("/ok")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn created() {
        let request = Request::builder()
            .method("POST")
            .uri("/items")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Mouse","quantity":2}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 201);
    }

    #[tokio::test]
    async fn no_content() {
        let request = Request::builder()
            .method("DELETE")
            .uri("/items/1")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 204);
    }

    #[tokio::test]
    async fn bad_request() {
        let request = Request::builder()
            .method("GET")
            .uri("/items/0")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }

    #[tokio::test]
    async fn missing() {
        let request = Request::builder()
            .method("GET")
            .uri("/items/99")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 404);
    }

    #[tokio::test]
    async fn conflict() {
        let request = Request::builder()
            .method("POST")
            .uri("/items")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Keyboard","quantity":2}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 409);
    }

    #[tokio::test]
    async fn unprocessable() {
        let request = Request::builder()
            .method("POST")
            .uri("/items")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Mouse","quantity":-1}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn server_error() {
        let request = Request::builder()
            .method("GET")
            .uri("/report")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 500);
    }
}
