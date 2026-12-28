use axum::{
    Json, Router,
    extract::rejection::JsonRejection,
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

#[derive(Deserialize)]
struct CreateEmployee {
    name: String,
    email: String,
    department: Option<String>,
}

#[derive(Serialize)]
struct Employee {
    id: u32,
    name: String,
    email: String,
    department: String,
}

fn validate(input: &CreateEmployee) -> Result<(), &'static str> {
    if input.name.trim().is_empty() {
        return Err("Name is required");
    }
    if !input.email.contains('@') {
        return Err("A valid email is required");
    }
    Ok(())
}

async fn create_employee(payload: Result<Json<CreateEmployee>, JsonRejection>) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request");
    };
    if let Err(message) = validate(&input) {
        return failure(StatusCode::BAD_REQUEST, message);
    }

    let employee = Employee {
        id: 1,
        name: input.name.trim().to_string(),
        email: input.email.trim().to_lowercase(),
        department: input.department.unwrap_or_else(|| "General".to_string()),
    };
    success(StatusCode::CREATED, employee)
}

fn build_router() -> Router {
    Router::new().route("/employees", post(create_employee))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3014";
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
    async fn rejects_invalid_email() {
        let request = Request::post("/employees")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Asha","email":"asha"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
