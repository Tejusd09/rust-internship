use axum::{Json, Router, extract::Query, routing::get};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

#[derive(Clone, Serialize)]
struct Product {
    name: &'static str,
    category: &'static str,
    price: u32,
}

#[derive(Deserialize)]
struct ProductFilter {
    category: Option<String>,
    max_price: Option<u32>,
    limit: Option<usize>,
}

async fn search_products(
    Query(filter): Query<ProductFilter>,
) -> Json<SuccessResponse<Vec<Product>>> {
    let products = vec![
        Product {
            name: "Laptop",
            category: "electronics",
            price: 55000,
        },
        Product {
            name: "Mouse",
            category: "electronics",
            price: 800,
        },
        Product {
            name: "Notebook",
            category: "stationery",
            price: 120,
        },
    ];

    let results = products
        .into_iter()
        .filter(|product| {
            filter
                .category
                .as_ref()
                .is_none_or(|category| product.category == category)
        })
        .filter(|product| filter.max_price.is_none_or(|max| product.price <= max))
        .take(filter.limit.unwrap_or(10))
        .collect();

    Json(SuccessResponse { data: results })
}

#[derive(Serialize)]
struct Employee {
    id: u32,
    name: &'static str,
    department: &'static str,
}

#[derive(Deserialize)]
struct EmployeeFilter {
    department: Option<String>,
}

async fn list_employees(
    Query(filter): Query<EmployeeFilter>,
) -> Json<SuccessResponse<Vec<Employee>>> {
    let employees = vec![
        Employee {
            id: 1,
            name: "Rahul",
            department: "IT",
        },
        Employee {
            id: 2,
            name: "Priya",
            department: "HR",
        },
        Employee {
            id: 3,
            name: "Amit",
            department: "IT",
        },
    ];

    let results = employees
        .into_iter()
        .filter(|employee| {
            filter
                .department
                .as_ref()
                .is_none_or(|department| employee.department.eq_ignore_ascii_case(department))
        })
        .collect();

    Json(SuccessResponse { data: results })
}

#[derive(Serialize)]
struct Task {
    id: u32,
    title: &'static str,
    status: &'static str,
}

#[derive(Deserialize)]
struct TaskFilter {
    status: Option<String>,
}

async fn list_tasks(Query(filter): Query<TaskFilter>) -> Json<SuccessResponse<Vec<Task>>> {
    let tasks = vec![
        Task {
            id: 1,
            title: "Learn Rust",
            status: "pending",
        },
        Task {
            id: 2,
            title: "Install Cargo",
            status: "completed",
        },
    ];

    let results = tasks
        .into_iter()
        .filter(|task| {
            filter
                .status
                .as_ref()
                .is_none_or(|status| task.status == status)
        })
        .collect();

    Json(SuccessResponse { data: results })
}

fn build_router() -> Router {
    Router::new()
        .route("/products", get(search_products))
        .route("/employees", get(list_employees))
        .route("/tasks", get(list_tasks))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3013";
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Could not bind the server address");
    println!("Server running at http://{address}");
    axum::serve(listener, build_router())
        .await
        .expect("Server stopped unexpectedly");
}
