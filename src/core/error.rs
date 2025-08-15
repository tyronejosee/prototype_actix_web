use actix_web::{HttpResponse, ResponseError};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Authentication error: {0}")]
    AuthError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Internal server error: {0}")]
    InternalError(String),

    #[error("Bad request: {0}")]
    BadRequest(String),
}

#[derive(Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        let error_response = ErrorResponse {
            error: self.to_string(),
            message: match self {
                AppError::DatabaseError(_) => "Database operation failed".to_string(),
                AppError::AuthError(_) => "Authentication failed".to_string(),
                AppError::ValidationError(_) => "Invalid input data".to_string(),
                AppError::NotFound(_) => "Resource not found".to_string(),
                AppError::InternalError(_) => "Internal server error".to_string(),
                AppError::BadRequest(_) => "Bad request".to_string(),
            },
        };

        match self {
            AppError::DatabaseError(_) => HttpResponse::InternalServerError().json(error_response),
            AppError::AuthError(_) => HttpResponse::Unauthorized().json(error_response),
            AppError::ValidationError(_) => HttpResponse::BadRequest().json(error_response),
            AppError::NotFound(_) => HttpResponse::NotFound().json(error_response),
            AppError::InternalError(_) => HttpResponse::InternalServerError().json(error_response),
            AppError::BadRequest(_) => HttpResponse::BadRequest().json(error_response),
        }
    }
}
