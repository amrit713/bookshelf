use domain::errors::domain_error::DomainError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Domain error: {0}")]
    Domain(#[from] DomainError),

    #[error("Internal application error")]
    Internal,
}
