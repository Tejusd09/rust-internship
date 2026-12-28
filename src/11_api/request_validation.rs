use axum::{
    Json, Router,
    extract::{
        Path,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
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

#[derive(Deserialize, Serialize)]
struct EmployeeInput {
    name: String,
    email: String,
    salary: f64,
}

#[derive(Deserialize, Serialize)]
struct TaskInput {
    title: String,
    status: String,
}

#[derive(Serialize)]
struct Identifier {
    id: u32,
}

fn rejection_message(rejection: JsonRejection) -> String {
    match rejection {
        JsonRejection::JsonDataError(_) => "A required field is missing or invalid".to_string(),
        JsonRejection::JsonSyntaxError(_) => "Request body is not valid JSON".to_string(),
        JsonRejection::MissingJsonContentType(_) => {
            "Content-Type must be application/json".to_string()
        }
        _ => "Invalid request body".to_string(),
    }
}

fn is_valid_email(email: &str) -> bool {
    let Some((user, domain)) = email.split_once('@') else {
        return false;
    };
    !user.is_empty()
        && !email.contains(' ')
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

fn validate_employee(input: &EmployeeInput) -> Result<(), &'static str> {
    if input.name.trim().is_empty() {
        return Err("Name cannot be empty");
    }
    if !is_valid_email(&input.email) {
        return Err("Invalid email format");
    }
    if input.salary < 0.0 {
        return Err("Salary cannot be negative");
    }
    Ok(())
}

fn validate_task(input: &TaskInput) -> Result<(), &'static str> {
    if input.title.trim().is_empty() {
        return Err("Task title cannot be empty");
    }
    if !["pending", "in_progress", "completed"].contains(&input.status.as_str()) {
        return Err("Invalid task status");
    }
    Ok(())
}

async fn check_id(path: Result<Path<u32>, PathRejection>) -> Response {
    match path {
        Ok(Path(id)) if id > 0 => success(StatusCode::OK, Identifier { id }),
        _ => failure(StatusCode::BAD_REQUEST, "Invalid identifier"),
    }
}

async fn create_employee(payload: Result<Json<EmployeeInput>, JsonRejection>) -> Response {
    let input = match payload {
        Ok(Json(input)) => input,
        Err(rejection) => return failure(StatusCode::BAD_REQUEST, &rejection_message(rejection)),
    };
    match validate_employee(&input) {
        Ok(()) => success(StatusCode::CREATED, input),
        Err(message) => failure(StatusCode::UNPROCESSABLE_ENTITY, message),
    }
}

async fn create_task(payload: Result<Json<TaskInput>, JsonRejection>) -> Response {
    let input = match payload {
        Ok(Json(input)) => input,
        Err(rejection) => return failure(StatusCode::BAD_REQUEST, &rejection_message(rejection)),
    };
    match validate_task(&input) {
        Ok(()) => success(StatusCode::CREATED, input),
        Err(message) => failure(StatusCode::UNPROCESSABLE_ENTITY, message),
    }
}

fn build_router() -> Router {
    Router::new()
        .route("/employees/{id}", get(check_id))
        .route("/employees", post(create_employee))
        .route("/tasks", post(create_task))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3038";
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
    async fn valid_employee() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"name":"Rahul","email":"rahul@example.com","salary":50000}"#,
            ))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 201);
    }

    #[tokio::test]
    async fn empty_name() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"name":" ","email":"rahul@example.com","salary":50000}"#,
            ))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn bad_email() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"name":"Rahul","email":"rahul","salary":50000}"#,
            ))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn negative_salary() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(
                r#"{"name":"Rahul","email":"rahul@example.com","salary":-1}"#,
            ))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn missing_field() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Rahul"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }

    #[tokio::test]
    async fn invalid_id() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees/abc")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }

    #[tokio::test]
    async fn zero_id() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees/0")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }

    #[tokio::test]
    async fn empty_title() {
        let request = Request::builder()
            .method("POST")
            .uri("/tasks")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":"","status":"pending"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn bad_status() {
        let request = Request::builder()
            .method("POST")
            .uri("/tasks")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":"Learn Rust","status":"later"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }
}
