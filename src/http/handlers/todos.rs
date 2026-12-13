use laravel::axum::body::Bytes;
use laravel::axum::http::HeaderMap;
use laravel::axum::http::header::CONTENT_TYPE;
use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::errors::AppError;
use crate::models::Todo;

#[derive(Debug, Deserialize)]
pub struct CreateTodo {
    pub title: String,
    pub content: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTodo {
    pub title: Option<String>,
    pub content: Option<String>,
    pub completed: Option<bool>,
}

pub async fn index() -> Result<Json<Vec<Todo>>, AppError> {
    Ok(Json(Todo::ordered().await?))
}

pub async fn store(headers: HeaderMap, body: Bytes) -> Result<Created<Todo>, AppError> {
    let input: CreateTodo = parse_json(&headers, &body)?;
    let content = input.content.unwrap_or_default();

    let todo = create!(Todo {
        title: input.title,
        content
    })
    .await
    .map_err(AppError::internal("Failed to create todo"))?;

    Ok(Created(todo))
}

pub async fn update(
    Params(id): Params<i64>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Todo>, AppError> {
    let input: UpdateTodo = parse_json(&headers, &body)?;
    let mut todo = Todo::lookup(id).await?;

    let title = input.title.unwrap_or_else(|| todo.title.clone());
    let content = input.content.unwrap_or_else(|| todo.content.clone());
    let completed = input.completed.unwrap_or(todo.completed);

    update!(todo {
        title,
        content,
        completed,
        updated_at: laravel::now()
    })
    .await
    .map_err(AppError::internal("Failed to update todo"))?;

    Ok(Json(todo))
}

pub async fn destroy(Params(id): Params<i64>) -> Result<NoContent, AppError> {
    Todo::lookup(id)
        .await?
        .delete()
        .await
        .map_err(AppError::internal("Failed to delete todo"))?;

    Ok(NoContent)
}

// The body is read as raw bytes because the framework answers malformed JSON
// with its own HTML 400 page before a `Request` handler runs.
fn parse_json<T: DeserializeOwned>(headers: &HeaderMap, body: &[u8]) -> Result<T, AppError> {
    if !is_json(headers) {
        return Err(AppError::bad_request(
            "Content-Type must be application/json",
        ));
    }
    serde_json::from_slice(body).map_err(AppError::bad_request)
}

fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|media_type| media_type.trim().eq_ignore_ascii_case("application/json"))
}
