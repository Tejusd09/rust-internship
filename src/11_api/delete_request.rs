use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get},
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

#[derive(Clone, Serialize)]
struct Employee {
    id: u32,
    name: String,
    department: String,
}

fn sample_employees() -> Vec<Employee> {
    vec![
        Employee {
            id: 1,
            name: "Rahul".to_string(),
            department: "IT".to_string(),
        },
        Employee {
            id: 2,
            name: "Priya".to_string(),
            department: "HR".to_string(),
        },
    ]
}

type EmployeeStore = Arc<Mutex<Vec<Employee>>>;

async fn list_employees(State(store): State<EmployeeStore>) -> Response {
    let employees = store.lock().expect("Employee store lock");
    success(StatusCode::OK, employees.clone())
}

async fn delete_employee(State(store): State<EmployeeStore>, Path(id): Path<u32>) -> Response {
    let mut employees = store.lock().expect("Employee store lock");
    let count_before = employees.len();
    employees.retain(|employee| employee.id != id);

    if employees.len() == count_before {
        return failure(StatusCode::NOT_FOUND, "Employee not found");
    }
    StatusCode::NO_CONTENT.into_response()
}

fn build_router() -> Router {
    let store: EmployeeStore = Arc::new(Mutex::new(sample_employees()));
    Router::new()
        .route("/employees", get(list_employees))
        .route("/employees/{id}", delete(delete_employee))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3035";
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
    async fn deletes_employee() {
        let request = Request::builder()
            .method("DELETE")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 204);
    }

    #[tokio::test]
    async fn missing_employee() {
        let request = Request::builder()
            .method("DELETE")
            .uri("/employees/9")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 404);
    }
}
