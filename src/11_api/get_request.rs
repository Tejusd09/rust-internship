use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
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

async fn list_employees() -> Json<SuccessResponse<Vec<Employee>>> {
    success(sample_employees())
}

fn build_router() -> Router {
    Router::new().route("/employees", get(list_employees))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3031";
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
    async fn lists_employees() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }
}
