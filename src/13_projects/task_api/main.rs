mod handlers;
mod models;
mod storage;

use std::env;

use axum::{
    Router,
    routing::{get, patch},
};
use sqlx::postgres::PgPoolOptions;

use storage::TaskStore;

fn build_router(store: TaskStore) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route(
            "/tasks",
            get(handlers::list_tasks).post(handlers::create_task),
        )
        .route(
            "/tasks/{id}",
            get(handlers::get_task)
                .put(handlers::update_task)
                .delete(handlers::delete_task),
        )
        .route("/tasks/{id}/status", patch(handlers::update_status))
        .with_state(store)
}

async fn create_store() -> TaskStore {
    dotenvy::dotenv().ok();
    let Ok(database_url) = env::var("DATABASE_URL") else {
        println!("DATABASE_URL is not set. Using in-memory task storage.");
        return TaskStore::memory();
    };

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to PostgreSQL");
    sqlx::raw_sql(include_str!("../../12_database/schema.sql"))
        .execute(&pool)
        .await
        .expect("Could not create the database tables");

    println!("Using PostgreSQL task storage.");
    TaskStore::Postgres(pool)
}

#[tokio::main]
async fn main() {
    let store = create_store().await;
    let address = "127.0.0.1:3020";
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Could not bind the server address");

    println!("Task Management API running at http://{address}");
    axum::serve(listener, build_router(store))
        .await
        .expect("Server stopped unexpectedly");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    fn json_request(method: &str, uri: &str, body: &'static str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap()
    }

    #[tokio::test]
    async fn task_lifecycle_returns_expected_status_codes() {
        let app = build_router(TaskStore::memory());

        let steps = [
            (
                json_request("POST", "/tasks", r#"{"title":"Write report"}"#),
                StatusCode::CREATED,
            ),
            (json_request("GET", "/tasks", ""), StatusCode::OK),
            (json_request("GET", "/tasks/1", ""), StatusCode::OK),
            (
                json_request(
                    "PUT",
                    "/tasks/1",
                    r#"{"title":"Write report","status":"in_progress"}"#,
                ),
                StatusCode::OK,
            ),
            (
                json_request("PATCH", "/tasks/1/status", r#"{"status":"completed"}"#),
                StatusCode::OK,
            ),
            (json_request("DELETE", "/tasks/1", ""), StatusCode::OK),
            (json_request("GET", "/tasks/1", ""), StatusCode::NOT_FOUND),
        ];

        for (request, expected) in steps {
            let response = app.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), expected);
        }
    }

    #[tokio::test]
    async fn empty_title_is_rejected() {
        let app = build_router(TaskStore::memory());
        let request = json_request("POST", "/tasks", r#"{"title":"  "}"#);
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }
}
