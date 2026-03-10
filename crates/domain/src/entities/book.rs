use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::value_objects::{book_id::BookId, book_status::BookStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: BookId,
    pub title: String,
    pub author: String,
    pub status: BookStatus,
    pub created_at: DateTime<Utc>,
}

impl Book {
    pub fn new(title: String, author: String) -> Self {
        Self {
            id: BookId::new(),
            title,
            author,
            status: BookStatus::WantToRead,
            created_at: Utc::now(),
        }
    }

    pub fn mark_reading(&mut self) {
        self.status = BookStatus::Reading
    }

    pub fn mark_finished(&mut self) {
        self.status = BookStatus::Finished;
    }
}
