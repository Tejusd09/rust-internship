use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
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

type EmployeeStore = Arc<Mutex<Vec<Employee>>>;

async fn create_employee(
    State(store): State<EmployeeStore>,
    payload: Result<Json<NewEmployee>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request body");
    };
    if input.name.trim().is_empty() || input.department.trim().is_empty() {
        return failure(StatusCode::BAD_REQUEST, "Name and department are required");
    }

    let mut employees = store.lock().expect("Employee store lock");
    let employee = Employee {
        id: employees.len() as u32 + 1,
        name: input.name,
        department: input.department,
    };
    employees.push(employee.clone());
    success(StatusCode::CREATED, employee)
}

fn build_router() -> Router {
    let store: EmployeeStore = Arc::new(Mutex::new(Vec::new()));
    Router::new()
        .route("/employees", post(create_employee))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3032";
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
    async fn creates_employee() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Rahul","department":"IT"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 201);
    }

    #[tokio::test]
    async fn rejects_missing_field() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Rahul"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }
}
