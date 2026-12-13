use laravel::db::{self, values};
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::errors::AppError;
use crate::models::Todo;

#[laravel::input]
pub struct NewTodo {
    title: String,
}

pub async fn show() -> Result<View, AppError> {
    let todos = Todo::ordered().await?;

    Ok(view("todos.index", data! { todos }))
}

pub async fn store(request: Request) -> Result<View, AppError> {
    let input: NewTodo = request.parse().map_err(AppError::bad_request)?;

    create!(Todo { title: input.title })
        .await
        .map_err(AppError::internal("Failed to create todo (HTML)"))?;

    let todos = Todo::ordered().await?;

    Ok(view("todos.index", data! { todos }).fragment("todos"))
}

pub async fn toggle(Params(id): Params<i64>) -> Result<View, AppError> {
    let updated = Todo::query()
        .filter(Todo::id.eq(id))
        .update_values(values! { completed: db::raw!("NOT completed") })
        .await
        .map_err(AppError::internal("Failed to toggle todo"))?;

    if updated == 0 {
        return Err(AppError::not_found());
    }

    let todo = Todo::lookup(id).await?;

    Ok(view("todos.item", data! { todo }))
}

pub async fn destroy(Params(id): Params<i64>) -> Result<(), AppError> {
    Todo::lookup(id)
        .await?
        .delete()
        .await
        .map_err(AppError::internal("Failed to delete todo (HTML)"))?;

    Ok(())
}
