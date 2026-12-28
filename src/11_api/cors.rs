use axum::{
    Json, Router,
    http::{HeaderValue, Method, header},
    routing::get,
};
use serde::Serialize;
use tower_http::cors::CorsLayer;

#[derive(Serialize)]
struct SuccessResponse<T> {
    data: T,
}

fn success<T: Serialize>(data: T) -> Json<SuccessResponse<T>> {
    Json(SuccessResponse { data })
}

const FRONTEND_ORIGIN: &str = "http://localhost:5173";

#[derive(Serialize)]
struct Employee {
    id: u32,
    name: &'static str,
    department: &'static str,
}

async fn list_employees() -> Json<SuccessResponse<Vec<Employee>>> {
    success(vec![Employee {
        id: 1,
        name: "Rahul",
        department: "IT",
    }])
}

fn build_router() -> Router {
    let cors = CorsLayer::new()
        .allow_origin(HeaderValue::from_static(FRONTEND_ORIGIN))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([header::CONTENT_TYPE, header::ACCEPT]);

    Router::new()
        .route("/employees", get(list_employees))
        .layer(cors)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3042";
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
    async fn allows_local_frontend_origin() {
        let request = Request::get("/employees")
            .header("origin", FRONTEND_ORIGIN)
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(
            response.headers()["access-control-allow-origin"],
            FRONTEND_ORIGIN
        );
    }
}
