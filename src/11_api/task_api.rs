use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU32, Ordering},
};

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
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

const STATUSES: [&str; 3] = ["pending", "in_progress", "completed"];

#[derive(Clone, Serialize)]
struct Task {
    id: u32,
    title: String,
    description: String,
    status: String,
}

#[derive(Deserialize)]
struct TaskInput {
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default = "default_status")]
    status: String,
}

fn default_status() -> String {
    "pending".to_string()
}

#[derive(Deserialize)]
struct TaskPatch {
    title: Option<String>,
    description: Option<String>,
    status: Option<String>,
}

#[derive(Deserialize)]
struct StatusInput {
    status: String,
}

#[derive(Deserialize)]
struct TaskQuery {
    status: Option<String>,
    search: Option<String>,
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

struct AppState {
    tasks: Mutex<Vec<Task>>,
    next_id: AtomicU32,
}

type SharedState = Arc<AppState>;

fn parse_id(path: Result<Path<u32>, PathRejection>) -> Option<u32> {
    match path {
        Ok(Path(id)) if id > 0 => Some(id),
        _ => None,
    }
}

fn validate(task: &Task) -> Result<(), &'static str> {
    if task.title.trim().is_empty() {
        return Err("Task title cannot be empty");
    }
    if !STATUSES.contains(&task.status.as_str()) {
        return Err("Invalid task status");
    }
    Ok(())
}

fn from_input(id: u32, input: TaskInput) -> Task {
    Task {
        id,
        title: input.title.trim().to_string(),
        description: input.description,
        status: input.status,
    }
}

fn apply_patch(state: &AppState, id: u32, patch: TaskPatch) -> Response {
    let mut tasks = state.tasks.lock().expect("Task lock");
    let Some(task) = tasks.iter_mut().find(|task| task.id == id) else {
        return failure(StatusCode::NOT_FOUND, "Task not found");
    };

    let mut updated = task.clone();
    if let Some(title) = patch.title {
        updated.title = title.trim().to_string();
    }
    if let Some(description) = patch.description {
        updated.description = description;
    }
    if let Some(status) = patch.status {
        updated.status = status;
    }
    if let Err(message) = validate(&updated) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, message);
    }

    *task = updated.clone();
    success(StatusCode::OK, updated)
}

async fn health() -> Response {
    success(StatusCode::OK, Health { status: "healthy" })
}

async fn list_tasks(
    State(state): State<SharedState>,
    query: Result<Query<TaskQuery>, QueryRejection>,
) -> Response {
    let Ok(Query(query)) = query else {
        return failure(StatusCode::BAD_REQUEST, "Invalid query parameters");
    };
    if let Some(status) = &query.status
        && !STATUSES.contains(&status.as_str())
    {
        return failure(StatusCode::BAD_REQUEST, "Invalid task status");
    }

    let tasks = state.tasks.lock().expect("Task lock");
    let results: Vec<Task> = tasks
        .iter()
        .filter(|task| {
            query
                .status
                .as_ref()
                .is_none_or(|status| &task.status == status)
        })
        .filter(|task| {
            query.search.as_ref().is_none_or(|term| {
                let term = term.to_lowercase();
                task.title.to_lowercase().contains(&term)
                    || task.description.to_lowercase().contains(&term)
            })
        })
        .cloned()
        .collect();
    success(StatusCode::OK, results)
}

async fn get_task(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid task ID");
    };
    let tasks = state.tasks.lock().expect("Task lock");
    match tasks.iter().find(|task| task.id == id) {
        Some(task) => success(StatusCode::OK, task.clone()),
        None => failure(StatusCode::NOT_FOUND, "Task not found"),
    }
}

async fn create_task(
    State(state): State<SharedState>,
    payload: Result<Json<TaskInput>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "A valid task title is required");
    };
    let mut task = from_input(0, input);
    if let Err(message) = validate(&task) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, message);
    }
    task.id = state.next_id.fetch_add(1, Ordering::SeqCst);
    state.tasks.lock().expect("Task lock").push(task.clone());
    success(StatusCode::CREATED, task)
}

async fn replace_task(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
    payload: Result<Json<TaskInput>, JsonRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid task ID");
    };
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "A valid task title is required");
    };
    let updated = from_input(id, input);
    if let Err(message) = validate(&updated) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, message);
    }

    let mut tasks = state.tasks.lock().expect("Task lock");
    match tasks.iter_mut().find(|task| task.id == id) {
        Some(task) => {
            *task = updated.clone();
            success(StatusCode::OK, updated)
        }
        None => failure(StatusCode::NOT_FOUND, "Task not found"),
    }
}

async fn update_task(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
    payload: Result<Json<TaskPatch>, JsonRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid task ID");
    };
    let Ok(Json(patch)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request body");
    };
    if patch.title.is_none() && patch.description.is_none() && patch.status.is_none() {
        return failure(
            StatusCode::BAD_REQUEST,
            "Provide at least one field to update",
        );
    }
    apply_patch(&state, id, patch)
}

async fn update_status(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
    payload: Result<Json<StatusInput>, JsonRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid task ID");
    };
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Task status is required");
    };
    apply_patch(
        &state,
        id,
        TaskPatch {
            title: None,
            description: None,
            status: Some(input.status),
        },
    )
}

async fn delete_task(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid task ID");
    };
    let mut tasks = state.tasks.lock().expect("Task lock");
    match tasks.iter().position(|task| task.id == id) {
        Some(index) => {
            tasks.remove(index);
            StatusCode::NO_CONTENT.into_response()
        }
        None => failure(StatusCode::NOT_FOUND, "Task not found"),
    }
}

async fn not_found() -> Response {
    failure(StatusCode::NOT_FOUND, "Route not found")
}

fn build_router() -> Router {
    let state = Arc::new(AppState {
        tasks: Mutex::new(vec![Task {
            id: 1,
            title: "Learn Rust".to_string(),
            description: "Practice REST API development".to_string(),
            status: "pending".to_string(),
        }]),
        next_id: AtomicU32::new(2),
    });

    Router::new()
        .route("/health", get(health))
        .route("/tasks", get(list_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task)
                .put(replace_task)
                .patch(update_task)
                .delete(delete_task),
        )
        .route("/tasks/{id}/status", axum::routing::patch(update_status))
        .fallback(not_found)
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3049";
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
    async fn list() {
        let request = Request::builder()
            .method("GET")
            .uri("/tasks?status=pending&search=rust")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn bad_filter() {
        let request = Request::builder()
            .method("GET")
            .uri("/tasks?status=later")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }

    #[tokio::test]
    async fn get_one() {
        let request = Request::builder()
            .method("GET")
            .uri("/tasks/1")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn missing() {
        let request = Request::builder()
            .method("GET")
            .uri("/tasks/9")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 404);
    }

    #[tokio::test]
    async fn create() {
        let request = Request::builder()
            .method("POST")
            .uri("/tasks")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":"Write tests"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 201);
    }

    #[tokio::test]
    async fn empty_title() {
        let request = Request::builder()
            .method("POST")
            .uri("/tasks")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":""}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn replace() {
        let request = Request::builder()
            .method("PUT")
            .uri("/tasks/1")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"title":"Learn Axum","description":"Build routes","status":"in_progress"}"#,
            ))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn patch() {
        let request = Request::builder()
            .method("PATCH")
            .uri("/tasks/1")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"description":"Updated"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn status() {
        let request = Request::builder()
            .method("PATCH")
            .uri("/tasks/1/status")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"status":"completed"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn bad_status() {
        let request = Request::builder()
            .method("PATCH")
            .uri("/tasks/1/status")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"status":"later"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn remove() {
        let request = Request::builder()
            .method("DELETE")
            .uri("/tasks/1")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 204);
    }
}
