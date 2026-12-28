use axum::{Json, Router, extract::Query, routing::get};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

#[derive(Serialize)]
struct Employee {
    id: u32,
    name: &'static str,
    department: &'static str,
}

#[derive(Deserialize)]
struct EmployeeQuery {
    department: Option<String>,
    search: Option<String>,
}

#[derive(Serialize)]
struct Task {
    id: u32,
    title: &'static str,
    status: &'static str,
}

#[derive(Deserialize)]
struct TaskQuery {
    status: Option<String>,
}

async fn search_employees(
    Query(query): Query<EmployeeQuery>,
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
            query
                .department
                .as_ref()
                .is_none_or(|department| employee.department.eq_ignore_ascii_case(department))
        })
        .filter(|employee| {
            query
                .search
                .as_ref()
                .is_none_or(|term| employee.name.to_lowercase().contains(&term.to_lowercase()))
        })
        .collect();
    success(results)
}

async fn filter_tasks(Query(query): Query<TaskQuery>) -> Json<SuccessResponse<Vec<Task>>> {
    let tasks = vec![
        Task {
            id: 1,
            title: "Learn Rust",
            status: "pending",
        },
        Task {
            id: 2,
            title: "Build an API",
            status: "in_progress",
        },
        Task {
            id: 3,
            title: "Install Cargo",
            status: "completed",
        },
    ];

    let results = tasks
        .into_iter()
        .filter(|task| {
            query
                .status
                .as_ref()
                .is_none_or(|status| task.status.eq_ignore_ascii_case(status))
        })
        .collect();
    success(results)
}

fn build_router() -> Router {
    Router::new()
        .route("/employees", get(search_employees))
        .route("/tasks", get(filter_tasks))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3046";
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
    async fn search() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees?search=Rahul")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn filter() {
        let request = Request::builder()
            .method("GET")
            .uri("/tasks?status=pending")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }
}
