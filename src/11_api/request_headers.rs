use axum::{
    Json, Router,
    http::{HeaderMap, HeaderValue, StatusCode, header},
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
struct HeaderInfo {
    client: String,
    language: String,
    user_agent: String,
}

fn read_header(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
}

async fn show_headers(headers: HeaderMap) -> Response {
    let Some(client) = read_header(&headers, "x-client-name") else {
        return failure(StatusCode::BAD_REQUEST, "X-Client-Name header is required");
    };

    let info = HeaderInfo {
        client,
        language: read_header(&headers, header::ACCEPT_LANGUAGE.as_str())
            .unwrap_or_else(|| "en".to_string()),
        user_agent: read_header(&headers, header::USER_AGENT.as_str())
            .unwrap_or_else(|| "unknown".to_string()),
    };

    let mut response = success(StatusCode::OK, info);
    response
        .headers_mut()
        .insert("x-api-version", HeaderValue::from_static("1.0"));
    response
}

fn build_router() -> Router {
    Router::new().route("/headers", get(show_headers))
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3036";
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
    async fn requires_client_header() {
        let request = Request::builder()
            .method("GET")
            .uri("/headers")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }
}
