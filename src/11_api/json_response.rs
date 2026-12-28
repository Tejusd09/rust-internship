use axum::{Json, Router, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

#[derive(Serialize)]
struct Address {
    city: String,
    country: String,
}

#[derive(Serialize)]
struct Employee {
    id: u32,
    name: String,
    department: String,
    phone: Option<String>,
    skills: Vec<String>,
    address: Address,
}

fn employee(id: u32, name: &str, phone: Option<&str>) -> Employee {
    Employee {
        id,
        name: name.to_string(),
        department: "IT".to_string(),
        phone: phone.map(str::to_string),
        skills: vec!["Rust".to_string(), "SQL".to_string()],
        address: Address {
            city: "Pune".to_string(),
            country: "India".to_string(),
        },
    }
}

async fn one_employee() -> Json<SuccessResponse<Employee>> {
    success(employee(1, "Rahul", Some("9876543210")))
}

async fn all_employees() -> Json<SuccessResponse<Vec<Employee>>> {
    success(vec![
        employee(1, "Rahul", Some("9876543210")),
        employee(2, "Priya", None),
    ])
}

async fn summary() -> Json<SuccessResponse<serde_json::Value>> {
    success(serde_json::json!({
        "department": "IT",
        "employee_count": 2
    }))
}

fn build_router() -> Router {
    Router::new()
        .route("/employee", get(one_employee))
        .route("/employees", get(all_employees))
        .route("/summary", get(summary))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3037";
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
    async fn returns_employees() {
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
