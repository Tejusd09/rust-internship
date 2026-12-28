# Internship Report

## Introduction

Rust is a modern systems programming language that combines high performance with strong guarantees for memory safety. It is compiled to native machine code and checks ownership and borrowing rules at compile time, which removes many classes of memory errors before a program runs.

Rust is increasingly used in backend development. Its asynchronous ecosystem, led by Tokio and frameworks such as Axum, supports services that handle many concurrent requests efficiently. Libraries such as Serde and SQLx make it practical to exchange JSON data and work with relational databases.

This repository presents practical Rust programming work. It begins with language fundamentals and progresses through ownership, collections, custom types, error handling, concurrency and serialization to REST API development with Axum and PostgreSQL integration.

---

## Objectives

- Understand Rust programming fundamentals.
- Improve logical and analytical programming skills.
- Understand ownership and borrowing.
- Learn memory-safe programming.
- Implement functions and collections.
- Understand structs, enums, traits and generics.
- Learn asynchronous programming.
- Implement JSON serialization.
- Develop REST APIs using Axum.
- Understand PostgreSQL integration.
- Develop independent practical coding skills.

---

## Tools and Technologies

| Tool or technology | Use in this repository |
| --- | --- |
| Rust | Programming language for all examples and projects |
| Cargo | Builds, runs, formats and tests the project and manages dependencies |
| Visual Studio Code | Editor configuration in `.vscode/extensions.json` recommends rust-analyzer and REST Client |
| Git | Version control repository with a configured `.gitignore` |
| Axum | Web framework for routing and HTTP handlers |
| Tokio | Asynchronous runtime for tasks and servers |
| Serde | Serialization and deserialization of JSON data |
| Tower and tower-http | Middleware layers, CORS configuration and router testing |
| PostgreSQL | Relational database for employee and task records |
| SQLx | Asynchronous database access and connection pooling |
| curl | Command-line testing of API endpoints |

---

## Practical Work

The repository is organized by topic. Each concept has its own source file and can be executed independently.

### Rust Fundamentals

Programs in `src/01_basics` cover variables, mutability, shadowing, constants, data types, type casting, user input and formatting, followed by practical calculations such as temperature conversion, simple interest and salary calculation.

### Operators

`src/01_basics` demonstrates arithmetic, assignment, comparison, logical and bitwise operators and operator precedence.

### Control Flow

`src/02_control_flow` implements conditions, `match` expressions and loops, and applies them to problems such as grading, factorial, Fibonacci, prime checking and palindromes.

### Functions

`src/03_functions` covers function declarations, parameters, return values, expressions, closures and higher-order functions, with calculators for percentage, salary and discounts.

### Ownership and Borrowing

`src/04_ownership` explains stack and heap memory, moves, Copy and Clone, references, slices and lifetime annotations.

### Collections

`src/05_collections` uses arrays, tuples, vectors, strings, hash maps and iterators to manage marks, employees, inventory and word counts.

### Structs and Enums

`src/06_types` models students, employees, bank accounts and products with structs, and represents order status and payment methods with enums.

### Traits and Generics

A `Notification` trait defines shared behavior, and generic functions and a generic data container show reusable type-safe code.

### Error Handling

`src/07_errors` uses `Option`, `Result`, custom errors, the `?` operator and input validation.

### File Handling

`src/08_files` creates, reads, writes and appends files in a project-local folder and stores structured data as CSV lines.

### Modules and Packages

`Cargo.toml` exposes every example as a Cargo binary, and the task management API is organized into separate modules.

### Concurrency

`src/09_concurrency` uses threads, channels and mutexes to run work in parallel and share data safely.

### Asynchronous Programming

Async functions and Tokio tasks show how concurrent work is expressed with `async` and `.await`.

### JSON Serialization

`src/10_json` converts employee and product structs to and from JSON, including nested objects, optional fields and arrays.

### REST API Development

`src/11_api` contains a separate executable example for each REST API concept. Together they cover HTTP fundamentals, CRUD operations, request handling, shared state, middleware, CORS and two complete in-memory APIs.

| Topic | Implementation |
| --- | --- |
| REST and HTTP fundamentals | `http_basics.rs` presents the client-server exchange, headers, bodies, methods and status codes. |
| Axum framework | `basic_server.rs` and `hello_api.rs` start a server with Tokio, `TcpListener` and `Router`. |
| Routes and handlers | `get_request.rs`, `post_request.rs`, `put_request.rs`, `patch_request.rs` and `delete_request.rs` implement each operation. `multiple_routes.rs` and `router_nesting.rs` organize routes, including an `/api/v1` prefix. |
| Request and response | `request_headers.rs` reads and writes headers, and `response_models.rs` defines reusable response models. |
| JSON handling | `json_request.rs` and `json_response.rs` use Serde with struct models and optional fields. |
| Path and query parameters | `path_parameters.rs`, `query_parameters.rs`, `pagination.rs` and `search_filter.rs` identify, filter, search and page through resources. |
| HTTP status codes | `status_codes.rs` demonstrates 200, 201, 204, 400, 404, 409, 422 and 500. |
| Shared state | `shared_state.rs` shares employee and task storage with `Arc`, `Mutex` and atomic identifiers. `async_handlers.rs` shows concurrent asynchronous work. |
| Middleware | `middleware.rs` logs the method, path, status and timing of each request. |
| CORS | `cors.rs` allows requests from the local frontend origin `http://localhost:5173`. |
| API validation | `request_validation.rs` checks names, emails, identifiers, required fields, salaries, task titles and task statuses. |
| Health check | `health_check.rs` reports service status at `GET /health`. |
| Employee management API | `employee_api.rs` provides full CRUD, search, department filtering and pagination. |
| Task management API | `task_api.rs` provides full CRUD, status updates, filtering, search and validation. |
| API testing | Requests are available in `api.http`, and router tests run with `cargo test`. |

Responses follow a consistent format: successful results are returned in `data`, failures in `error.message`, and `204 No Content` responses have an empty body.

### PostgreSQL Integration

`src/12_database/` connects to PostgreSQL with SQLx and performs employee CRUD operations. The task management API stores tasks in PostgreSQL when a database is configured.

---

## Concepts Implemented

| Area | Concepts | Location |
| --- | --- | --- |
| Fundamentals | Variables, mutability, shadowing, constants, data types, casting, input, formatting | `src/01_basics` |
| Operators | Arithmetic, assignment, comparison, logical, bitwise, precedence | `src/01_basics` |
| Control flow | `if`, `match`, `for`, `while`, `loop`, `break`, `continue` | `src/02_control_flow` |
| Functions | Parameters, return values, expressions, closures, higher-order functions | `src/03_functions` |
| Ownership | Moves, Copy, Clone, borrowing, slices, lifetimes | `src/04_ownership` |
| Collections | Arrays, tuples, vectors, strings, hash maps, iterators | `src/05_collections` |
| Custom types | Structs, enums, methods, traits, generics | `src/06_types` |
| Error handling | `Option`, `Result`, custom errors, `?`, validation | `src/07_errors` |
| File handling | Create, read, write, append, structured data | `src/08_files` |
| Modules | Cargo, modules, visibility, dependencies | `Cargo.toml`, `src/13_projects/task_api` |
| Concurrency | Threads, channels, mutex, async, Tokio tasks | `src/09_concurrency` |
| Serialization | Serde, JSON objects, arrays, optional fields | `src/10_json` |
| Backend | HTTP, Axum routing, extractors, state, status codes, validation, middleware, CORS, pagination, search and filtering | `src/11_api` |
| Database | Connection pooling, CRUD, parameterized queries | `src/12_database/` |

---

## Mini Projects

### 1. Command-Line Calculator

**Objective:** Build a menu-driven calculator that performs arithmetic operations safely.

**Technologies used:** Rust, Cargo, Standard library

**Run:** `cargo run --bin calculator`

#### Features implemented

- Addition
- Subtraction
- Multiplication
- Division
- Modulus
- User input
- Menu-driven interface
- Input validation, including division by zero

#### Concepts applied

- Functions
- Enums
- Match expressions
- Loops
- Result
- Number parsing

#### Expected output

```text
10 + 4 = 14
Cannot divide by zero.
10 % 3 = 1
```

### 2. Student Management System

**Objective:** Manage student records and calculate academic results.

**Technologies used:** Rust, Cargo, Standard library

**Run:** `cargo run --bin student_management`

#### Features implemented

- Add student
- View students
- Search student
- Update student
- Delete student
- Calculate percentage
- Calculate grade

#### Concepts applied

- Structs
- Vectors
- Methods
- Iterators
- Option and Result
- Input validation

#### Expected output

```text
Student added.
Roll 1: Asha (CS) - 85.00% - Grade A
Result for Asha Rao
  Math: 95
  Science: 90
  English: 88
  Total: 273
  Percentage: 91.00%
  Grade: A+
Deleted Asha Rao.
```

### 3. Bank Account Management System

**Objective:** Model bank accounts and process deposits and withdrawals with validation.

**Technologies used:** Rust, Cargo, Standard library

**Run:** `cargo run --bin bank_account`

#### Features implemented

- Create account
- Deposit money
- Withdraw money
- Check balance
- Display account information
- Transaction validation

#### Concepts applied

- Structs
- Enums
- Methods
- Vectors
- Result
- Mutable borrowing

#### Expected output

```text
Account created. Your account number is 1001.
Deposit successful. New balance: 1500.00
Withdrawal successful. New balance: 1300.00
Current balance: 1300.00
```

### 4. Employee Management System

**Objective:** Manage employee records in memory and calculate salary details.

**Technologies used:** Rust, Cargo, Standard library

**Run:** `cargo run --bin employee_management`

#### Features implemented

- Register employee
- Display employees
- Search employee
- Update employee
- Delete employee
- Calculate salary
- Filter by department

#### Concepts applied

- Structs
- Vectors
- Methods
- Iterators and filtering
- Maps for department counts
- Result

#### Expected output

```text
Employee registered.
ID 1: Rahul | Engineering | Basic salary: 50000.00
Salary for Rahul Mehta
  Basic salary: 60000.00
  Allowance:    12000.00
  Gross salary: 72000.00
  Tax:          7200.00
  Net salary:   64800.00
Deleted Rahul Mehta.
```

### 5. Task Management REST API

**Objective:** Provide a REST API for creating, viewing, updating and deleting tasks.

**Technologies used:** Rust, Axum, Tokio, Serde, PostgreSQL, SQLx

**Run:** `cargo run --bin task_management_api`

#### Features implemented

- Create task
- View all tasks
- View an individual task
- Update task
- Delete task
- Task status management
- JSON request and response
- Request validation
- HTTP status codes
- PostgreSQL storage when DATABASE_URL is set, otherwise in-memory storage

#### Concepts applied

- Modules
- Structs and enums
- Error handling with Result
- Async functions
- JSON serialization
- Shared application state
- Parameterized SQL queries

#### Endpoints

```text
GET     /health
GET     /tasks
GET     /tasks/{id}
POST    /tasks
PUT     /tasks/{id}
PATCH   /tasks/{id}/status
DELETE  /tasks/{id}
```

#### Files

| File | Purpose |
| --- | --- |
| `main.rs` | Builds the router and starts the server |
| `handlers.rs` | Handles HTTP requests |
| `models.rs` | Task models, validation and response structures |
| `storage.rs` | PostgreSQL and in-memory storage |

#### Expected output

```text
Task Management API running at http://127.0.0.1:3020

POST /tasks
201 {"data":{"id":1,"title":"Build REST API","description":"Create the task endpoints","status":"pending"}}

PATCH /tasks/1/status
200 {"data":{"id":1,"title":"Build REST API","description":"Add request validation","status":"completed"}}

GET /tasks/1 (after deletion)
404 {"error":{"message":"Task not found"}}
```

### 6. Employee Management REST API

**Objective:** Expose employee records through a REST API with in-memory storage.

**Technologies used:** Rust, Axum, Tokio, Serde

**Run:** `cargo run --bin employee_api`

#### Features implemented

- Create, list and read employees
- Replace and partially update employees
- Delete employees
- Search by name and filter by department
- Pagination
- Request validation and consistent JSON responses

#### Expected output

```text
GET /employees?search=Rahul
200 {"data":[{"id":1,"name":"Rahul","department":"IT"}],"pagination":{"page":1,"limit":10,"total":1}}

GET /employees/99
404 {"error":{"message":"Employee not found"}}
```

### 7. In-Memory Task REST API

**Objective:** Manage tasks through a self-contained REST API.

**Technologies used:** Rust, Axum, Tokio, Serde

**Run:** `cargo run --bin task_api`

#### Features implemented

- Create, list and read tasks
- Replace and partially update tasks
- Update task status
- Delete tasks
- Filter by status and search by text
- Request validation

#### Expected output

```text
GET /tasks/1
200 {"data":{"id":1,"title":"Learn Rust","description":"Practice REST API development","status":"pending"}}

POST /tasks (empty title)
422 {"error":{"message":"Task title cannot be empty"}}
```

---

## Learning Outcomes

The work in this repository demonstrates the following knowledge and skills:

- Writing readable Rust programs with variables, types, operators and control flow.
- Breaking problems into functions and reusing logic with closures.
- Applying ownership, borrowing and lifetimes to write memory-safe code.
- Storing and processing data with collections and iterators.
- Modeling application data with structs and enums.
- Defining shared behavior with traits and reusable code with generics.
- Handling missing values and failures with `Option` and `Result`.
- Reading and writing files.
- Organizing a project with Cargo and modules.
- Running concurrent work with threads and asynchronous tasks.
- Exchanging data through JSON serialization.
- Designing and implementing REST APIs with Axum.
- Handling path, query, header and JSON input with validation and suitable status codes.
- Managing shared state, middleware and CORS in an API.
- Testing API endpoints with `curl`, `api.http` and automated tests.
- Integrating PostgreSQL through SQLx.
- Combining these concepts in complete mini projects.

---

## Conclusion

This repository follows a progression from basic Rust syntax to backend application development. The early modules establish variables, operators, control flow and functions. Ownership and borrowing introduce Rust's approach to memory safety, and collections and custom types provide the tools to model application data.

Error handling, file handling, modules, concurrency and JSON serialization prepare the ground for server-side programming. These concepts come together in the Axum examples and the task management REST API, which validates requests, returns structured JSON responses and stores data in PostgreSQL.

The completed repository serves as a practical reference for learning Rust and building backend services.
