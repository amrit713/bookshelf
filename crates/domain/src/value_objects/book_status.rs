use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BookStatus {
    WantToRead,
    Reading,
    Finished,
}

impl BookStatus {
    pub fn is_finished(&self) -> bool {
        matches!(self, BookStatus::Finished)
    }
}
