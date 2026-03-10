use axum::{
    Router,
    routing::{get},
};
use std::sync::Arc;
use crate::state::app_state::AppState;
use crate::handlers::book_handler::*;

pub fn routes(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/books", get(get_books).post(create_book))
        .route(
            "/books/{id}",
            get(get_book).patch(update_status).delete(delete_book),
        )
        .with_state(state)
}
