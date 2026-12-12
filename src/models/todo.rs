use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serializer;

use crate::errors::AppError;

#[model]
pub struct Todo {
    pub id: i64,
    pub title: String,
    #[default]
    pub content: String,
    #[default]
    pub completed: bool,
    #[serde(serialize_with = "sqlite_datetime")]
    pub created_at: Timestamp,
    #[serde(serialize_with = "sqlite_datetime")]
    pub updated_at: Timestamp,
}

impl Todo {
    pub async fn ordered() -> Result<Vec<Todo>, AppError> {
        Todo::query()
            .order_by(Todo::id.asc())
            .get()
            .await
            .map_err(AppError::internal("Failed to fetch todos"))
    }

    pub async fn lookup(id: i64) -> Result<Todo, AppError> {
        Todo::find(id)
            .await
            .map_err(AppError::internal("Failed to fetch todo"))?
            .ok_or_else(AppError::not_found)
    }
}

fn sqlite_datetime<S: Serializer>(
    timestamp: &Timestamp,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&timestamp.strftime("%Y-%m-%d %H:%M:%S"))
}
