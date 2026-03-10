use application::services::book_service::BookService;
use std::sync::Arc;

pub struct AppState {
    pub book_service: Arc<BookService>,
}
