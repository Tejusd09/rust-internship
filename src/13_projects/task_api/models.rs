use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

pub const TASK_STATUSES: [&str; 3] = ["pending", "in_progress", "completed"];

#[derive(Clone, Serialize, sqlx::FromRow)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub description: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct TaskInput {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub status: Option<String>,
}

#[derive(Deserialize)]
pub struct StatusInput {
    pub status: String,
}

pub struct ValidTask {
    pub title: String,
    pub description: String,
    pub status: String,
}

pub fn validate_status(status: &str) -> Result<String, ApiError> {
    let status = status.trim().to_lowercase();
    if TASK_STATUSES.contains(&status.as_str()) {
        Ok(status)
    } else {
        Err(ApiError::BadRequest(
            "Status must be pending, in_progress or completed".to_string(),
        ))
    }
}

pub fn validate_task(input: TaskInput) -> Result<ValidTask, ApiError> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(ApiError::BadRequest("Title is required".to_string()));
    }
    if title.chars().count() > 150 {
        return Err(ApiError::BadRequest(
            "Title must be 150 characters or fewer".to_string(),
        ));
    }

    let status = validate_status(input.status.as_deref().unwrap_or("pending"))?;
    Ok(ValidTask {
        title,
        description: input.description.trim().to_string(),
        status,
    })
}

#[derive(Serialize)]
pub struct SuccessResponse<T> {
    pub data: T,
}

#[derive(Serialize)]
pub struct Message {
    pub message: &'static str,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: ErrorBody,
}

#[derive(Serialize)]
struct ErrorBody {
    message: String,
}

pub fn success<T: Serialize>(status: StatusCode, data: T) -> Response {
    (status, Json(SuccessResponse { data })).into_response()
}

pub enum ApiError {
    BadRequest(String),
    NotFound,
    Database,
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        eprintln!("Database error: {error}");
        ApiError::Database
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            ApiError::NotFound => (StatusCode::NOT_FOUND, "Task not found".to_string()),
            ApiError::Database => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not complete the request".to_string(),
            ),
        };
        let body = ErrorResponse {
            error: ErrorBody { message },
        };
        (status, Json(body)).into_response()
    }
}
