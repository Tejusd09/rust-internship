use std::env;

use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};

const EMPLOYEE_COLUMNS: &str = "id, name, email, department, salary::float8 AS salary";

#[derive(FromRow)]
struct Employee {
    id: i32,
    name: String,
    email: String,
    department: Option<String>,
    salary: Option<f64>,
}

impl Employee {
    fn display(&self) {
        let department = self.department.as_deref().unwrap_or("Unassigned");
        let salary = self.salary.unwrap_or(0.0);
        println!(
            "#{} {} <{}> | {department} | {salary:.2}",
            self.id, self.name, self.email
        );
    }
}

async fn insert_employee(
    pool: &PgPool,
    name: &str,
    email: &str,
    department: &str,
    salary: f64,
) -> Result<Employee, sqlx::Error> {
    let query = format!(
        "INSERT INTO employees (name, email, department, salary)
         VALUES ($1, $2, $3, $4::float8::numeric(10, 2))
         RETURNING {EMPLOYEE_COLUMNS}"
    );
    sqlx::query_as::<_, Employee>(&query)
        .bind(name)
        .bind(email)
        .bind(department)
        .bind(salary)
        .fetch_one(pool)
        .await
}

async fn list_employees(pool: &PgPool) -> Result<Vec<Employee>, sqlx::Error> {
    let query = format!("SELECT {EMPLOYEE_COLUMNS} FROM employees ORDER BY id");
    sqlx::query_as::<_, Employee>(&query).fetch_all(pool).await
}

async fn find_employee(pool: &PgPool, id: i32) -> Result<Option<Employee>, sqlx::Error> {
    let query = format!("SELECT {EMPLOYEE_COLUMNS} FROM employees WHERE id = $1");
    sqlx::query_as::<_, Employee>(&query)
        .bind(id)
        .fetch_optional(pool)
        .await
}

async fn update_salary(
    pool: &PgPool,
    id: i32,
    salary: f64,
) -> Result<Option<Employee>, sqlx::Error> {
    let query = format!(
        "UPDATE employees SET salary = $1::float8::numeric(10, 2)
         WHERE id = $2
         RETURNING {EMPLOYEE_COLUMNS}"
    );
    sqlx::query_as::<_, Employee>(&query)
        .bind(salary)
        .bind(id)
        .fetch_optional(pool)
        .await
}

async fn delete_employee(pool: &PgPool, id: i32) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM employees WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}

async fn run_crud(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("schema.sql"))
        .execute(pool)
        .await?;

    let email = "sample.employee@example.com";
    sqlx::query("DELETE FROM employees WHERE email = $1")
        .bind(email)
        .execute(pool)
        .await?;

    let created = insert_employee(pool, "Ananya Rao", email, "Engineering", 60000.0).await?;
    println!("Inserted:");
    created.display();

    println!("All employees:");
    for employee in list_employees(pool).await? {
        employee.display();
    }

    if let Some(updated) = update_salary(pool, created.id, 65000.0).await? {
        println!("Updated:");
        updated.display();
    }

    if let Some(found) = find_employee(pool, created.id).await? {
        println!("Selected by id:");
        found.display();
    }

    let deleted = delete_employee(pool, created.id).await?;
    println!("Deleted sample employee: {deleted}");
    Ok(())
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let Ok(database_url) = env::var("DATABASE_URL") else {
        eprintln!("DATABASE_URL is not set. Copy .env.example to .env first.");
        std::process::exit(1);
    };
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Could not connect to PostgreSQL");

    if let Err(error) = run_crud(&pool).await {
        eprintln!("Database operation failed: {error}");
        std::process::exit(1);
    }
    pool.close().await;
}
