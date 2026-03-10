use std::sync::Arc;

use domain::{
    entities::book::Book,
    repository::book_repository::BookRepository,
    value_objects::{book_id::BookId, book_status::BookStatus},
};

use crate::errors::app_error::AppError;

pub struct BookService {
    repo: Arc<dyn BookRepository>,
}

impl BookService {
    pub fn new(repo: Arc<dyn BookRepository>) -> Self {
        Self { repo }
    }

    pub async fn add_book(&self, title: String, author: String) -> Result<Book, AppError> {
        let book = Book::new(title, author);
        let saved = self.repo.create(book).await?;
        Ok(saved)
    }

    pub async fn list_books(&self) -> Result<Vec<Book>, AppError> {
        let books = self.repo.find_all().await?;

        Ok(books)
    }

    pub async fn get_book(&self, id: BookId) -> Result<Option<Book>, AppError> {
        let book = self.repo.find_by_id(id).await?;

        Ok(book)
    }

    pub async fn update_status(&self, id: BookId, status: BookStatus) -> Result<Book, AppError> {
        let updated = self.repo.update_status(id, status).await?;

        Ok(updated)
    }

    pub async fn delete_book(&self, id: BookId) -> Result<(), AppError> {
        self.repo.delete(id).await?;

        Ok(())
    }
}
