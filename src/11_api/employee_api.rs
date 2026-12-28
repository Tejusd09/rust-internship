use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU32, Ordering},
};

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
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
struct Employee {
    id: u32,
    name: String,
    department: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    salary: Option<f64>,
}

#[derive(Deserialize)]
struct EmployeeInput {
    name: String,
    department: String,
    email: Option<String>,
    salary: Option<f64>,
}

#[derive(Deserialize)]
struct EmployeePatch {
    name: Option<String>,
    department: Option<String>,
    email: Option<String>,
    salary: Option<f64>,
}

#[derive(Deserialize)]
struct EmployeeQuery {
    department: Option<String>,
    search: Option<String>,
    page: Option<usize>,
    limit: Option<usize>,
}

#[derive(Serialize)]
struct Pagination {
    page: usize,
    limit: usize,
    total: usize,
}

#[derive(Serialize)]
struct EmployeeList {
    data: Vec<Employee>,
    pagination: Pagination,
}

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

struct AppState {
    employees: Mutex<Vec<Employee>>,
    next_id: AtomicU32,
}

type SharedState = Arc<AppState>;

fn parse_id(path: Result<Path<u32>, PathRejection>) -> Option<u32> {
    match path {
        Ok(Path(id)) if id > 0 => Some(id),
        _ => None,
    }
}

fn is_valid_email(email: &str) -> bool {
    match email.split_once('@') {
        Some((user, domain)) => {
            !user.is_empty()
                && !email.contains(' ')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        }
        None => false,
    }
}

fn validate(employee: &Employee) -> Result<(), &'static str> {
    if employee.name.trim().is_empty() {
        return Err("Name cannot be empty");
    }
    if employee.department.trim().is_empty() {
        return Err("Department cannot be empty");
    }
    if let Some(email) = &employee.email
        && !is_valid_email(email)
    {
        return Err("Invalid email format");
    }
    if employee.salary.is_some_and(|salary| salary < 0.0) {
        return Err("Salary cannot be negative");
    }
    Ok(())
}

fn from_input(id: u32, input: EmployeeInput) -> Employee {
    Employee {
        id,
        name: input.name.trim().to_string(),
        department: input.department.trim().to_string(),
        email: input.email,
        salary: input.salary,
    }
}

async fn health() -> Response {
    success(StatusCode::OK, Health { status: "healthy" })
}

async fn list_employees(
    State(state): State<SharedState>,
    query: Result<Query<EmployeeQuery>, QueryRejection>,
) -> Response {
    let Ok(Query(query)) = query else {
        return failure(StatusCode::BAD_REQUEST, "Invalid query parameters");
    };
    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(10);
    if page == 0 || limit == 0 || limit > 100 {
        return failure(
            StatusCode::BAD_REQUEST,
            "Page must be at least 1 and limit must be between 1 and 100",
        );
    }

    let employees = state.employees.lock().expect("Employee lock");
    let matches: Vec<Employee> = employees
        .iter()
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
        .cloned()
        .collect();

    let total = matches.len();
    let data = matches
        .into_iter()
        .skip((page - 1).saturating_mul(limit))
        .take(limit)
        .collect();

    Json(EmployeeList {
        data,
        pagination: Pagination { page, limit, total },
    })
    .into_response()
}

async fn get_employee(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid employee ID");
    };
    let employees = state.employees.lock().expect("Employee lock");
    match employees.iter().find(|employee| employee.id == id) {
        Some(employee) => success(StatusCode::OK, employee.clone()),
        None => failure(StatusCode::NOT_FOUND, "Employee not found"),
    }
}

async fn create_employee(
    State(state): State<SharedState>,
    payload: Result<Json<EmployeeInput>, JsonRejection>,
) -> Response {
    let Ok(Json(input)) = payload else {
        return failure(
            StatusCode::BAD_REQUEST,
            "A valid name and department are required",
        );
    };
    let mut employee = from_input(0, input);
    if let Err(message) = validate(&employee) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, message);
    }

    let mut employees = state.employees.lock().expect("Employee lock");
    if employee.email.is_some() && employees.iter().any(|other| other.email == employee.email) {
        return failure(StatusCode::CONFLICT, "Email is already in use");
    }
    employee.id = state.next_id.fetch_add(1, Ordering::SeqCst);
    employees.push(employee.clone());
    success(StatusCode::CREATED, employee)
}

async fn replace_employee(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
    payload: Result<Json<EmployeeInput>, JsonRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid employee ID");
    };
    let Ok(Json(input)) = payload else {
        return failure(
            StatusCode::BAD_REQUEST,
            "A valid name and department are required",
        );
    };
    let updated = from_input(id, input);
    if let Err(message) = validate(&updated) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, message);
    }

    let mut employees = state.employees.lock().expect("Employee lock");
    match employees.iter_mut().find(|employee| employee.id == id) {
        Some(employee) => {
            *employee = updated.clone();
            success(StatusCode::OK, updated)
        }
        None => failure(StatusCode::NOT_FOUND, "Employee not found"),
    }
}

async fn update_employee(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
    payload: Result<Json<EmployeePatch>, JsonRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid employee ID");
    };
    let Ok(Json(patch)) = payload else {
        return failure(StatusCode::BAD_REQUEST, "Invalid request body");
    };
    if patch.name.is_none()
        && patch.department.is_none()
        && patch.email.is_none()
        && patch.salary.is_none()
    {
        return failure(
            StatusCode::BAD_REQUEST,
            "Provide at least one field to update",
        );
    }

    let mut employees = state.employees.lock().expect("Employee lock");
    let Some(employee) = employees.iter_mut().find(|employee| employee.id == id) else {
        return failure(StatusCode::NOT_FOUND, "Employee not found");
    };

    let mut updated = employee.clone();
    if let Some(name) = patch.name {
        updated.name = name.trim().to_string();
    }
    if let Some(department) = patch.department {
        updated.department = department.trim().to_string();
    }
    if patch.email.is_some() {
        updated.email = patch.email;
    }
    if patch.salary.is_some() {
        updated.salary = patch.salary;
    }
    if let Err(message) = validate(&updated) {
        return failure(StatusCode::UNPROCESSABLE_ENTITY, message);
    }

    *employee = updated.clone();
    success(StatusCode::OK, updated)
}

async fn delete_employee(
    State(state): State<SharedState>,
    path: Result<Path<u32>, PathRejection>,
) -> Response {
    let Some(id) = parse_id(path) else {
        return failure(StatusCode::BAD_REQUEST, "Invalid employee ID");
    };
    let mut employees = state.employees.lock().expect("Employee lock");
    match employees.iter().position(|employee| employee.id == id) {
        Some(index) => {
            employees.remove(index);
            StatusCode::NO_CONTENT.into_response()
        }
        None => failure(StatusCode::NOT_FOUND, "Employee not found"),
    }
}

async fn not_found() -> Response {
    failure(StatusCode::NOT_FOUND, "Route not found")
}

fn build_router() -> Router {
    let seed = [(1, "Rahul", "IT"), (2, "Priya", "HR"), (3, "Amit", "IT")]
        .into_iter()
        .map(|(id, name, department)| Employee {
            id,
            name: name.to_string(),
            department: department.to_string(),
            email: None,
            salary: None,
        })
        .collect();
    let state = Arc::new(AppState {
        employees: Mutex::new(seed),
        next_id: AtomicU32::new(4),
    });

    Router::new()
        .route("/health", get(health))
        .route("/employees", get(list_employees).post(create_employee))
        .route(
            "/employees/{id}",
            get(get_employee)
                .put(replace_employee)
                .patch(update_employee)
                .delete(delete_employee),
        )
        .fallback(not_found)
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let address = "127.0.0.1:3048";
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
    async fn list() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees?department=IT&page=1&limit=10")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn get_one() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn missing() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees/99")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 404);
    }

    #[tokio::test]
    async fn invalid_id() {
        let request = Request::builder()
            .method("GET")
            .uri("/employees/abc")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 400);
    }

    #[tokio::test]
    async fn create() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Meera","department":"Finance"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 201);
    }

    #[tokio::test]
    async fn invalid_create() {
        let request = Request::builder()
            .method("POST")
            .uri("/employees")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"","department":"IT"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 422);
    }

    #[tokio::test]
    async fn replace() {
        let request = Request::builder()
            .method("PUT")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"name":"Rahul Sharma","department":"IT"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn patch() {
        let request = Request::builder()
            .method("PATCH")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"department":"HR"}"#))
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 200);
    }

    #[tokio::test]
    async fn remove() {
        let request = Request::builder()
            .method("DELETE")
            .uri("/employees/1")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        let response = build_router().oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), 204);
    }
}
