use axum::{
    Json, Router,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;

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

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

#[derive(Serialize)]
struct Course {
    id: u32,
    title: &'static str,
    level: &'static str,
}

#[derive(Serialize)]
struct Page<T> {
    items: Vec<T>,
    total: usize,
}

enum ApiError {
    NotFound,
    InvalidId,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::NotFound => failure(StatusCode::NOT_FOUND, "Course not found"),
            ApiError::InvalidId => failure(StatusCode::BAD_REQUEST, "Invalid request"),
        }
    }
}

fn sample_courses() -> Vec<Course> {
    vec![
        Course {
            id: 1,
            title: "Rust Fundamentals",
            level: "Beginner",
        },
        Course {
            id: 2,
            title: "Axum APIs",
            level: "Intermediate",
        },
    ]
}

async fn ping() -> Response {
    success(
        StatusCode::OK,
        Message {
            message: "Request successful",
        },
    )
}

async fn list_courses() -> Response {
    let items = sample_courses();
    let total = items.len();
    success(StatusCode::OK, Page { items, total })
}

async fn get_course(Path(id): Path<u32>) -> Result<Response, ApiError> {
    if id == 0 {
        return Err(ApiError::InvalidId);
    }
    let course = sample_courses()
        .into_iter()
        .find(|course| course.id == id)
        .ok_or(ApiError::NotFound)?;
    Ok(success(StatusCode::OK, course))
}

fn build_router() -> Router {
    Router::new()
        .route("/ping", get(ping))
        .route("/courses", get(list_courses))
        .route("/courses/{id}", get(get_course))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3016";
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Could not bind the server address");
    println!("Server running at http://{address}");
    axum::serve(listener, build_router())
        .await
        .expect("Server stopped unexpectedly");
}
