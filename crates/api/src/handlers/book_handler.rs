use axum::{extract::{Path, State}, Json, http::StatusCode};
use serde::Deserialize;
use std::sync::Arc;

use crate::state::app_state::AppState;
use domain::{
    entities::book::Book,
    value_objects::{book_id::BookId, book_status::BookStatus},
};

#[derive(Deserialize)]
pub struct CreateBook {
    title: String,
    author: String,
}

pub async fn create_book(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateBook>,
) -> Result<Json<Book>, (StatusCode, String)> {
    let book = state
        .book_service
        .add_book(payload.title, payload.author)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to create book".to_string()))?;

    Ok(Json(book))
}

pub async fn get_books(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Book>>, (StatusCode, String)> {
    let books = state
        .book_service
        .list_books()
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch books".to_string()))?;
    Ok(Json(books))
}

pub async fn get_book(
    State(state): State<Arc<AppState>>,
    Path(id): Path<BookId>,
) -> Result<Json<Option<Book>>, (StatusCode, String)> {
    let book = state
        .book_service
        .get_book(id)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to fetch book".to_string()))?;
    Ok(Json(book))
}

pub async fn update_status(
    State(state): State<Arc<AppState>>,
    Path(id): Path<BookId>,
    Json(status): Json<BookStatus>,
) -> Result<Json<Book>, (StatusCode, String)> {
    let updated = state
        .book_service
        .update_status(id, status)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to update book".to_string()))?;
    Ok(Json(updated))
}

pub async fn delete_book(
    State(state): State<Arc<AppState>>,
    Path(id): Path<BookId>,
) -> Result<Json<()>, (StatusCode, String)> {
    state
        .book_service
        .delete_book(id)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Failed to delete book".to_string()))?;
    Ok(Json(()))
}
