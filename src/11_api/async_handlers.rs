use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use serde::Serialize;
use tokio::sync::RwLock;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

struct AppState {
    requests: AtomicU64,
    employees: RwLock<Vec<String>>,
}

type SharedState = Arc<AppState>;

#[derive(Serialize)]
struct Report {
    employees: usize,
    tasks: usize,
    requests_handled: u64,
}

#[derive(Serialize)]
struct Calculation {
    number: u64,
    square: u64,
}

async fn count_employees(state: &AppState) -> usize {
    tokio::task::yield_now().await;
    state.employees.read().await.len()
}

async fn count_tasks() -> usize {
    tokio::task::yield_now().await;
    4
}

async fn report(State(state): State<SharedState>) -> Json<SuccessResponse<Report>> {
    let requests_handled = state.requests.fetch_add(1, Ordering::Relaxed) + 1;
    let (employees, tasks) = tokio::join!(count_employees(&state), count_tasks());
    success(Report {
        employees,
        tasks,
        requests_handled,
    })
}

async fn square(Path(number): Path<u32>) -> Json<SuccessResponse<Calculation>> {
    let number = u64::from(number);
    let handle = tokio::spawn(async move { number * number });
    let result = handle.await.expect("Calculation task failed");
    success(Calculation {
        number,
        square: result,
    })
}

fn build_router() -> Router {
    let state = Arc::new(AppState {
        requests: AtomicU64::new(0),
        employees: RwLock::new(vec!["Rahul".to_string(), "Priya".to_string()]),
    });
    Router::new()
        .route("/report", get(report))
        .route("/square/{number}", get(square))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3040";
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
    async fn report_ok() {
        let request = Request::builder()
            .method("GET")
            .uri("/report")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn square_ok() {
        let request = Request::builder()
            .method("GET")
            .uri("/square/5")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }
}
