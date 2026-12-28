use axum::{Json, Router, extract::Path, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

#[derive(Serialize)]
struct Resource {
    id: u32,
    kind: &'static str,
    name: &'static str,
}

fn resource(id: u32, kind: &'static str, name: &'static str) -> Resource {
    Resource { id, kind, name }
}

async fn list_employees() -> Json<SuccessResponse<Vec<Resource>>> {
    success(vec![resource(1, "employee", "Rahul")])
}

async fn get_employee(Path(id): Path<u32>) -> Json<SuccessResponse<Resource>> {
    success(resource(id, "employee", "Rahul"))
}

async fn list_tasks() -> Json<SuccessResponse<Vec<Resource>>> {
    success(vec![resource(1, "task", "Learn Rust")])
}

async fn list_products() -> Json<SuccessResponse<Vec<Resource>>> {
    success(vec![resource(1, "product", "Laptop")])
}

async fn health() -> Json<SuccessResponse<&'static str>> {
    success("healthy")
}

fn employee_routes() -> Router {
    Router::new()
        .route("/", get(list_employees))
        .route("/{id}", get(get_employee))
}

fn task_routes() -> Router {
    Router::new().route("/tasks", get(list_tasks))
}

fn product_routes() -> Router {
    Router::new().route("/products", get(list_products))
}

fn api_v1_routes() -> Router {
    Router::new()
        .nest("/employees", employee_routes())
        .merge(task_routes())
        .merge(product_routes())
}

fn build_router() -> Router {
    Router::new()
        .route("/health", get(health))
        .nest("/api/v1", api_v1_routes())
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3043";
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
    async fn employees() {
        let request = Request::builder()
            .method("GET")
            .uri("/api/v1/employees")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn employee() {
        let request = Request::builder()
            .method("GET")
            .uri("/api/v1/employees/1")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn tasks() {
        let request = Request::builder()
            .method("GET")
            .uri("/api/v1/tasks")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn products() {
        let request = Request::builder()
            .method("GET")
            .uri("/api/v1/products")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }
}
