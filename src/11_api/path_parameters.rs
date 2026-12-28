use axum::{
    Json, Router,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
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

#[derive(Serialize)]
struct User {
    id: u32,
    name: &'static str,
}

#[derive(Serialize)]
struct Category {
    department: String,
    category: String,
}

async fn get_user(Path(id): Path<u32>) -> Response {
    let users = [(1, "Asha"), (2, "Rahul"), (3, "Meera")];
    match users.iter().find(|(user_id, _)| *user_id == id) {
        Some((id, name)) => success(StatusCode::OK, User { id: *id, name }),
        None => failure(StatusCode::NOT_FOUND, "User not found"),
    }
}

#[derive(Serialize)]
struct Product {
    id: u32,
    name: &'static str,
    price: u32,
}

#[derive(Serialize)]
struct Employee {
    id: u32,
    name: &'static str,
    department: &'static str,
}

async fn get_product(Path(id): Path<u32>) -> Response {
    let products = [(1, "Laptop", 55000), (2, "Mouse", 800)];
    match products.iter().find(|(product_id, _, _)| *product_id == id) {
        Some((id, name, price)) => success(
            StatusCode::OK,
            Product {
                id: *id,
                name,
                price: *price,
            },
        ),
        None => failure(StatusCode::NOT_FOUND, "Product not found"),
    }
}

async fn get_employee(Path(id): Path<u32>) -> Response {
    let employees = [(1, "Rahul", "IT"), (2, "Priya", "HR")];
    match employees
        .iter()
        .find(|(employee_id, _, _)| *employee_id == id)
    {
        Some((id, name, department)) => success(
            StatusCode::OK,
            Employee {
                id: *id,
                name,
                department,
            },
        ),
        None => failure(StatusCode::NOT_FOUND, "Employee not found"),
    }
}

async fn get_category(Path((department, category)): Path<(String, String)>) -> Response {
    success(
        StatusCode::OK,
        Category {
            department,
            category,
        },
    )
}

fn build_router() -> Router {
    Router::new()
        .route("/users/{id}", get(get_user))
        .route("/products/{id}", get(get_product))
        .route("/employees/{id}", get(get_employee))
        .route("/departments/{department}/{category}", get(get_category))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3012";
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Could not bind the server address");
    println!("Server running at http://{address}");
    axum::serve(listener, build_router())
        .await
        .expect("Server stopped unexpectedly");
}
