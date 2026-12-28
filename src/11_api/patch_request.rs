use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::patch,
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
struct EmployeePatch {
    name: Option<String>,
    department: Option<String>,
}

type EmployeeStore = Arc<Mutex<Vec<Employee>>>;

async fn update_employee(
    State(store): State<EmployeeStore>,
    Path(id): Path<u32>,
    payload: Result<Json<EmployeePatch>, JsonRejection>,
) -> Response {
    let Ok(Json(patch)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request body");
    };
    if patch.name.is_none() && patch.department.is_none() {
        return failure(
            StatusCode::BAD_REQUEST,
            "Provide at least one field to update",
        );
    }

    let mut employees = store.lock().expect("Employee store lock");
    let Some(employee) = employees.iter_mut().find(|employee| employee.id == id) else {
        return failure(StatusCode::NOT_FOUND, "Employee not found");
    };

    if let Some(name) = patch.name {
        employee.name = name;
    }
    if let Some(department) = patch.department {
        employee.department = department;
    }
    success(StatusCode::OK, employee.clone())
}

fn build_router() -> Router {
    let store: EmployeeStore = Arc::new(Mutex::new(sample_employees()));
    Router::new()
        .route("/employees/{id}", patch(update_employee))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3034";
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
    async fn patches_employee() {
        let request = Request::builder()
            .method("PATCH")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"department":"Finance"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn rejects_empty_patch() {
        let request = Request::builder()
            .method("PATCH")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::from(r#"{}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }
}
