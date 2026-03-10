use async_trait::async_trait;
use sqlx::{Pool, Postgres};

use domain::{
    entities::book::Book,
    errors::domain_error::DomainError,
    repository::book_repository::BookRepository,
    value_objects::{book_id::BookId, book_status::BookStatus},
};

pub struct PgBookRepository {
    pool: Pool<Postgres>,
}

impl PgBookRepository {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl BookRepository for PgBookRepository {
    async fn create(&self, book: Book) -> Result<Book, DomainError> {
        sqlx::query(
            "INSERT INTO books (id,title,author,status,created_at)
             VALUES ($1,$2,$3,$4,$5)",
        )
        .bind(book.id.value())
        .bind(&book.title)
        .bind(&book.author)
        .bind(format!("{:?}", book.status))
        .bind(book.created_at)
        .execute(&self.pool)
        .await
        .map_err(|_| DomainError::RepositoryError)?;

        Ok(book)
    }

    async fn find_all(&self) -> Result<Vec<Book>, DomainError> {
        let rows = sqlx::query("SELECT id,title,author,status,created_at FROM books")
            .fetch_all(&self.pool)
            .await
            .map_err(|_| DomainError::RepositoryError)?;

        let books = rows
            .into_iter()
            .map(|row| {
                use sqlx::Row;
                let status_str: String = row.get("status");
                let status = match status_str.as_str() {
                    "WantToRead" => BookStatus::WantToRead,
                    "Reading" => BookStatus::Reading,
                    "Finished" => BookStatus::Finished,
                    _ => BookStatus::WantToRead,
                };
                Book {
                    id: BookId::from_uuid(row.get("id")),
                    title: row.get("title"),
                    author: row.get("author"),
                    status,
                    created_at: row.get("created_at"),
                }
            })
            .collect();

        Ok(books)
    }

    async fn find_by_id(&self, id: BookId) -> Result<Option<Book>, DomainError> {
        use sqlx::Row;
        let row = sqlx::query("SELECT id,title,author,status,created_at FROM books WHERE id=$1")
            .bind(id.value())
            .fetch_optional(&self.pool)
            .await
            .map_err(|_| DomainError::RepositoryError)?;

        if let Some(row) = row {
            let status_str: String = row.get("status");
            let status = match status_str.as_str() {
                "WantToRead" => BookStatus::WantToRead,
                "Reading" => BookStatus::Reading,
                "Finished" => BookStatus::Finished,
                _ => BookStatus::WantToRead,
            };
            Ok(Some(Book {
                id: BookId::from_uuid(row.get("id")),
                title: row.get("title"),
                author: row.get("author"),
                status,
                created_at: row.get("created_at"),
            }))
        } else {
            Ok(None)
        }
    }

    async fn update_status(&self, id: BookId, status: BookStatus) -> Result<Book, DomainError> {
        sqlx::query("UPDATE books SET status=$1 WHERE id=$2")
            .bind(format!("{:?}", status))
            .bind(id.value())
            .execute(&self.pool)
            .await
            .map_err(|_| DomainError::RepositoryError)?;

        // To comply with BookRepository trait which returns `Book`,
        // we either re-fetch or just return an error if missing.
        // For simplicity, just call find_by_id.
        let book = self.find_by_id(id).await?;
        book.ok_or(DomainError::RepositoryError)
    }

    async fn delete(&self, id: BookId) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM books WHERE id=$1")
            .bind(id.value())
            .execute(&self.pool)
            .await
            .map_err(|_| DomainError::RepositoryError)?;

        Ok(())
    }
}
