use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};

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

#[derive(Clone, Serialize)]
struct Note {
    id: u32,
    title: String,
    content: String,
}

#[derive(Deserialize)]
struct NoteInput {
    title: String,
    content: String,
}

#[derive(Deserialize)]
struct NotePatch {
    title: Option<String>,
    content: Option<String>,
}

#[derive(Serialize)]
struct Message {
    message: &'static str,
}

struct NoteStore {
    notes: Vec<Note>,
    next_id: u32,
}

type SharedStore = Arc<Mutex<NoteStore>>;

fn is_valid(input: &NoteInput) -> bool {
    !input.title.trim().is_empty() && !input.content.trim().is_empty()
}

async fn list_notes(State(store): State<SharedStore>) -> Response {
    let store = store.lock().expect("Note store lock");
    success(StatusCode::OK, store.notes.clone())
}

async fn get_note(State(store): State<SharedStore>, Path(id): Path<u32>) -> Response {
    let store = store.lock().expect("Note store lock");
    match store.notes.iter().find(|note| note.id == id) {
        Some(note) => success(StatusCode::OK, note.clone()),
        None => failure(StatusCode::NOT_FOUND, "Note not found"),
    }
}

async fn create_note(
    State(store): State<SharedStore>,
    payload: Result<Json<NoteInput>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request");
    };
    if !is_valid(&input) {
        return failure(StatusCode::BAD_REQUEST, "Title and content are required");
    }

    let mut store = store.lock().expect("Note store lock");
    let note = Note {
        id: store.next_id,
        title: input.title,
        content: input.content,
    };
    store.next_id += 1;
    store.notes.push(note.clone());
    success(StatusCode::CREATED, note)
}

async fn replace_note(
    State(store): State<SharedStore>,
    Path(id): Path<u32>,
    payload: Result<Json<NoteInput>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request");
    };
    if !is_valid(&input) {
        return failure(StatusCode::BAD_REQUEST, "Title and content are required");
    }

    let mut store = store.lock().expect("Note store lock");
    match store.notes.iter_mut().find(|note| note.id == id) {
        Some(note) => {
            note.title = input.title;
            note.content = input.content;
            success(StatusCode::OK, note.clone())
        }
        None => failure(StatusCode::NOT_FOUND, "Note not found"),
    }
}

async fn patch_note(
    State(store): State<SharedStore>,
    Path(id): Path<u32>,
    payload: Result<Json<NotePatch>, JsonRejection>,
) -> Response {
    let Ok(Json(patch)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request");
    };

    let mut store = store.lock().expect("Note store lock");
    match store.notes.iter_mut().find(|note| note.id == id) {
        Some(note) => {
            if let Some(title) = patch.title {
                note.title = title;
            }
            if let Some(content) = patch.content {
                note.content = content;
            }
            success(StatusCode::OK, note.clone())
        }
        None => failure(StatusCode::NOT_FOUND, "Note not found"),
    }
}

async fn delete_note(State(store): State<SharedStore>, Path(id): Path<u32>) -> Response {
    let mut store = store.lock().expect("Note store lock");
    let before = store.notes.len();
    store.notes.retain(|note| note.id != id);
    if store.notes.len() == before {
        return failure(StatusCode::NOT_FOUND, "Note not found");
    }
    success(
        StatusCode::OK,
        Message {
            message: "Note deleted",
        },
    )
}

fn notes_router() -> Router<SharedStore> {
    Router::new()
        .route("/", get(list_notes).post(create_note))
        .route(
            "/{id}",
            get(get_note)
                .put(replace_note)
                .patch(patch_note)
                .delete(delete_note),
        )
}

fn build_router() -> Router {
    let store = Arc::new(Mutex::new(NoteStore {
        notes: vec![Note {
            id: 1,
            title: "Rust".to_string(),
            content: "Practice Axum routes".to_string(),
        }],
        next_id: 2,
    }));

    Router::new()
        .nest("/notes", notes_router())
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3011";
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
    async fn creates_a_note() {
        let request = Request::post("/notes")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"title":"API","content":"Test routes"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    #[tokio::test]
    async fn missing_note_returns_not_found() {
        let request = Request::get("/notes/99").body(Body::empty()).unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
