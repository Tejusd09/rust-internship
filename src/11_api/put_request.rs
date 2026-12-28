use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::put,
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

#[derive(Deserialize)]
struct EmployeeInput {
    name: String,
    department: String,
}

type EmployeeStore = Arc<Mutex<Vec<Employee>>>;

async fn replace_employee(
    State(store): State<EmployeeStore>,
    Path(id): Path<u32>,
    payload: Result<Json<EmployeeInput>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Name and department are required");
    };
    if input.name.trim().is_empty() || input.department.trim().is_empty() {
        return failure(StatusCode::BAD_REQUEST, "Name and department are required");
    }

    let mut employees = store.lock().expect("Employee store lock");
    match employees.iter_mut().find(|employee| employee.id == id) {
        Some(employee) => {
            *employee = Employee {
                id,
                name: input.name,
                department: input.department,
            };
            success(StatusCode::OK, employee.clone())
        }
        None => failure(StatusCode::NOT_FOUND, "Employee not found"),
    }
}

fn build_router() -> Router {
    let store: EmployeeStore = Arc::new(Mutex::new(sample_employees()));
    Router::new()
        .route("/employees/{id}", put(replace_employee))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3033";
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
    async fn replaces_employee() {
        let request = Request::builder()
            .method("PUT")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"name":"Rahul Sharma","department":"Finance"}"#,
            ))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn missing_employee() {
        let request = Request::builder()
            .method("PUT")
            .uri("/employees/9")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Rahul","department":"IT"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 404);
    }
}
