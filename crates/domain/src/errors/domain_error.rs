use thiserror::Error;

#[derive(Error, Debug)]
pub enum DomainError {
    #[error("Book not found")]
    BookNotFound,

    #[error("Invalid status transition")]
    InvalidStatus,

    #[error("Repository error")]
    RepositoryError,
}
