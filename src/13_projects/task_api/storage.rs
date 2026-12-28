use std::sync::{Arc, Mutex};

use sqlx::PgPool;

use crate::models::{ApiError, Task, ValidTask};

const TASK_COLUMNS: &str = "id, title, description, status";

pub struct MemoryStore {
    tasks: Vec<Task>,
    next_id: i32,
}

#[derive(Clone)]
pub enum TaskStore {
    Postgres(PgPool),
    Memory(Arc<Mutex<MemoryStore>>),
}

impl TaskStore {
    pub fn memory() -> Self {
        TaskStore::Memory(Arc::new(Mutex::new(MemoryStore {
            tasks: Vec::new(),
            next_id: 1,
        })))
    }

    pub async fn list(&self) -> Result<Vec<Task>, ApiError> {
        match self {
            TaskStore::Postgres(pool) => {
                let query = format!("SELECT {TASK_COLUMNS} FROM tasks ORDER BY id");
                Ok(sqlx::query_as::<_, Task>(&query).fetch_all(pool).await?)
            }
            TaskStore::Memory(store) => Ok(store.lock().expect("Task store lock").tasks.clone()),
        }
    }

    pub async fn find(&self, id: i32) -> Result<Task, ApiError> {
        let task = match self {
            TaskStore::Postgres(pool) => {
                let query = format!("SELECT {TASK_COLUMNS} FROM tasks WHERE id = $1");
                sqlx::query_as::<_, Task>(&query)
                    .bind(id)
                    .fetch_optional(pool)
                    .await?
            }
            TaskStore::Memory(store) => store
                .lock()
                .expect("Task store lock")
                .tasks
                .iter()
                .find(|task| task.id == id)
                .cloned(),
        };
        task.ok_or(ApiError::NotFound)
    }

    pub async fn create(&self, input: ValidTask) -> Result<Task, ApiError> {
        match self {
            TaskStore::Postgres(pool) => {
                let query = format!(
                    "INSERT INTO tasks (title, description, status)
                     VALUES ($1, $2, $3)
                     RETURNING {TASK_COLUMNS}"
                );
                Ok(sqlx::query_as::<_, Task>(&query)
                    .bind(input.title)
                    .bind(input.description)
                    .bind(input.status)
                    .fetch_one(pool)
                    .await?)
            }
            TaskStore::Memory(store) => {
                let mut store = store.lock().expect("Task store lock");
                let task = Task {
                    id: store.next_id,
                    title: input.title,
                    description: input.description,
                    status: input.status,
                };
                store.next_id += 1;
                store.tasks.push(task.clone());
                Ok(task)
            }
        }
    }

    pub async fn update(&self, id: i32, input: ValidTask) -> Result<Task, ApiError> {
        let task = match self {
            TaskStore::Postgres(pool) => {
                let query = format!(
                    "UPDATE tasks SET title = $1, description = $2, status = $3
                     WHERE id = $4
                     RETURNING {TASK_COLUMNS}"
                );
                sqlx::query_as::<_, Task>(&query)
                    .bind(input.title)
                    .bind(input.description)
                    .bind(input.status)
                    .bind(id)
                    .fetch_optional(pool)
                    .await?
            }
            TaskStore::Memory(store) => {
                let mut store = store.lock().expect("Task store lock");
                store
                    .tasks
                    .iter_mut()
                    .find(|task| task.id == id)
                    .map(|task| {
                        task.title = input.title;
                        task.description = input.description;
                        task.status = input.status;
                        task.clone()
                    })
            }
        };
        task.ok_or(ApiError::NotFound)
    }

    pub async fn delete(&self, id: i32) -> Result<(), ApiError> {
        let deleted = match self {
            TaskStore::Postgres(pool) => {
                let result = sqlx::query("DELETE FROM tasks WHERE id = $1")
                    .bind(id)
                    .execute(pool)
                    .await?;
                result.rows_affected() == 1
            }
            TaskStore::Memory(store) => {
                let mut store = store.lock().expect("Task store lock");
                let before = store.tasks.len();
                store.tasks.retain(|task| task.id != id);
                store.tasks.len() < before
            }
        };

        if deleted {
            Ok(())
        } else {
            Err(ApiError::NotFound)
        }
    }
}
