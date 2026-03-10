use async_trait::async_trait;

use crate::{
    entities::book::Book,
    errors::domain_error::DomainError,
    value_objects::{book_id::BookId, book_status::BookStatus},
};

#[async_trait]
pub trait BookRepository: Send + Sync {
    async fn create(&self, book: Book) -> Result<Book, DomainError>;

    async fn find_all(&self) -> Result<Vec<Book>, DomainError>;

    async fn find_by_id(&self, id: BookId) -> Result<Option<Book>, DomainError>;

    async fn update_status(&self, id: BookId, status: BookStatus) -> Result<Book, DomainError>;

    async fn delete(&self, id: BookId) -> Result<(), DomainError>;
}
