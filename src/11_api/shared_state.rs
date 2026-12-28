use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU32, Ordering},
};

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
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
struct Employee {
    id: u32,
    name: String,
    department: String,
}

#[derive(Deserialize)]
struct NewEmployee {
    name: String,
    department: String,
}

#[derive(Clone, Serialize)]
struct Task {
    id: u32,
    title: String,
}

#[derive(Deserialize)]
struct NewTask {
    title: String,
}

struct AppState {
    employees: Mutex<Vec<Employee>>,
    tasks: Mutex<Vec<Task>>,
    next_employee_id: AtomicU32,
    next_task_id: AtomicU32,
}

type SharedState = Arc<AppState>;

async fn list_employees(State(state): State<SharedState>) -> Response {
    let employees = state.employees.lock().expect("Employee lock");
    success(StatusCode::OK, employees.clone())
}

async fn add_employee(
    State(state): State<SharedState>,
    payload: Result<Json<NewEmployee>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request body");
    };
    let employee = Employee {
        id: state.next_employee_id.fetch_add(1, Ordering::SeqCst),
        name: input.name,
        department: input.department,
    };
    state
        .employees
        .lock()
        .expect("Employee lock")
        .push(employee.clone());
    success(StatusCode::CREATED, employee)
}

async fn list_tasks(State(state): State<SharedState>) -> Response {
    let tasks = state.tasks.lock().expect("Task lock");
    success(StatusCode::OK, tasks.clone())
}

async fn add_task(
    State(state): State<SharedState>,
    payload: Result<Json<NewTask>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request body");
    };
    let task = Task {
        id: state.next_task_id.fetch_add(1, Ordering::SeqCst),
        title: input.title,
    };
    state.tasks.lock().expect("Task lock").push(task.clone());
    success(StatusCode::CREATED, task)
}

fn build_router() -> Router {
    let state = Arc::new(AppState {
        employees: Mutex::new(Vec::new()),
        tasks: Mutex::new(Vec::new()),
        next_employee_id: AtomicU32::new(1),
        next_task_id: AtomicU32::new(1),
    });
    Router::new()
        .route("/employees", get(list_employees).post(add_employee))
        .route("/tasks", get(list_tasks).post(add_task))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3039";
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
    async fn adds_task() {
        let request = Request::builder()
            .method("POST")
            .uri("/tasks")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":"Learn Rust"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 201);
    }
}
