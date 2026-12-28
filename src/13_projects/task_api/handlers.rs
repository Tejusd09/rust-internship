use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    response::Response,
};

use crate::models::{
    ApiError, Message, StatusInput, TaskInput, ValidTask, success, validate_status, validate_task,
};
use crate::storage::TaskStore;

fn read_body<T>(payload: Result<Json<T>, JsonRejection>) -> Result<T, ApiError> {
    payload
        .map(|Json(body)| body)
        .map_err(|_| ApiError::BadRequest("Invalid request".to_string()))
}

fn read_id(path: Result<Path<i32>, PathRejection>) -> Result<i32, ApiError> {
    match path {
        Ok(Path(id)) if id > 0 => Ok(id),
        _ => Err(ApiError::BadRequest("Invalid task id".to_string())),
    }
}

pub async fn health() -> Response {
    success(
        StatusCode::OK,
        Message {
            message: "Task API is running",
        },
    )
}

pub async fn list_tasks(State(store): State<TaskStore>) -> Result<Response, ApiError> {
    let tasks = store.list().await?;
    Ok(success(StatusCode::OK, tasks))
}

pub async fn get_task(
    State(store): State<TaskStore>,
    path: Result<Path<i32>, PathRejection>,
) -> Result<Response, ApiError> {
    let task = store.find(read_id(path)?).await?;
    Ok(success(StatusCode::OK, task))
}

pub async fn create_task(
    State(store): State<TaskStore>,
    payload: Result<Json<TaskInput>, JsonRejection>,
) -> Result<Response, ApiError> {
    let input = validate_task(read_body(payload)?)?;
    let task = store.create(input).await?;
    Ok(success(StatusCode::CREATED, task))
}

pub async fn update_task(
    State(store): State<TaskStore>,
    path: Result<Path<i32>, PathRejection>,
    payload: Result<Json<TaskInput>, JsonRejection>,
) -> Result<Response, ApiError> {
    let id = read_id(path)?;
    let input = validate_task(read_body(payload)?)?;
    let task = store.update(id, input).await?;
    Ok(success(StatusCode::OK, task))
}

pub async fn update_status(
    State(store): State<TaskStore>,
    path: Result<Path<i32>, PathRejection>,
    payload: Result<Json<StatusInput>, JsonRejection>,
) -> Result<Response, ApiError> {
    let id = read_id(path)?;
    let status = validate_status(&read_body(payload)?.status)?;
    let current = store.find(id).await?;
    let task = store
        .update(
            id,
            ValidTask {
                title: current.title,
                description: current.description,
                status,
            },
        )
        .await?;
    Ok(success(StatusCode::OK, task))
}

pub async fn delete_task(
    State(store): State<TaskStore>,
    path: Result<Path<i32>, PathRejection>,
) -> Result<Response, ApiError> {
    store.delete(read_id(path)?).await?;
    Ok(success(
        StatusCode::OK,
        Message {
            message: "Task deleted",
        },
    ))
}
