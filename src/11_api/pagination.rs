use axum::{
    Json, Router,
    extract::{Query, rejection::QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct ErrorResponse {
    error: ErrorBody,
}

#[derive(Serialize)]
struct ErrorBody {
    message: String,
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
    id: usize,
    name: String,
    department: &'static str,
}

#[derive(Deserialize)]
struct PageQuery {
    page: Option<usize>,
    limit: Option<usize>,
}

#[derive(Serialize)]
struct Pagination {
    page: usize,
    limit: usize,
    total: usize,
}

#[derive(Serialize)]
struct PaginatedResponse<T> {
    data: Vec<T>,
    pagination: Pagination,
}

fn sample_employees() -> Vec<Employee> {
    (1..=25)
        .map(|id| Employee {
            id,
            name: format!("Employee {id}"),
            department: if id % 2 == 0 { "HR" } else { "IT" },
        })
        .collect()
}

async fn list_employees(query: Result<Query<PageQuery>, QueryRejection>) -> Response {
    let Ok(Query(query)) = query else {
        return failure(StatusCode::BAD_REQUEST, "Invalid pagination parameters");
    };
    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(10);
    if page == 0 || limit == 0 || limit > 100 {
        return failure(
            StatusCode::BAD_REQUEST,
            "Page must be at least 1 and limit must be between 1 and 100",
        );
    }

    let employees = sample_employees();
    let total = employees.len();
    let data = employees
        .into_iter()
        .skip((page - 1).saturating_mul(limit))
        .take(limit)
        .collect();

    Json(PaginatedResponse {
        data,
        pagination: Pagination { page, limit, total },
    })
    .into_response()
}

fn build_router() -> Router {
    Router::new().route("/employees", get(list_employees))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3045";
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
    async fn first_page() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees?page=1&limit=10")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn invalid_page() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees?page=0")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }
}
