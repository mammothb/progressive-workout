use axum::{
    BoxError,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

use crate::dto::{ApiResponse, RestApiResponse};

/// An enum that represents various types of errors that can occur in the
/// application. Implements the `std::error::Error` trait and the
/// `axum::response::IntoResponse` trait.
#[derive(Error, Debug)]
pub enum AppError {
    // #[error("Database error: {0}")]
    // DatabaseError(#[from] SqlxError), // Used for database-related errors
    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Internal server error")]
    InternalError,

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Forbidden Request")]
    Forbidden,

    /// Used for file-related errors
    #[error("File size exceeded")]
    FileSizeExceeded,
    #[error("File data is empty")]
    InvalidFileData,
    #[error("Invalid file name")]
    InvalidFileName,
    #[error("Unsupported file extension")]
    UnsupportedFileExtension,

    /// Used for authentication-related errors
    #[error("Invalid token")]
    InvalidToken,
    #[error("Missing credentials")]
    MissingCredentials,
    #[error("Token creation error")]
    TokenCreation,
    #[error("User not found")]
    UserNotFound,
    #[error("Wrong credentials")]
    WrongCredentials,
}

/// Converts the AppError enum into an HTTP response.
/// It maps the error to an appropriate HTTP status code and constructs a JSON response body.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = match self {
            // AppError::DatabaseError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::ValidationError(_) => StatusCode::BAD_REQUEST,
            AppError::Forbidden => StatusCode::FORBIDDEN,
            AppError::FileSizeExceeded
            | AppError::InvalidFileData
            | AppError::InvalidFileName
            | AppError::UnsupportedFileExtension => StatusCode::BAD_REQUEST,
            AppError::InvalidToken => StatusCode::UNAUTHORIZED,
            AppError::MissingCredentials => StatusCode::BAD_REQUEST,
            AppError::TokenCreation => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::UserNotFound => StatusCode::NOT_FOUND,
            AppError::WrongCredentials => StatusCode::UNAUTHORIZED,
        };
        let body = axum::Json(ApiResponse::<()> {
            status: status.as_u16(),
            message: self.to_string(),
            data: None,
        });

        (status, body).into_response()
    }
}

/// Error handling middleware. Takes a BoxError as input and returns a HTTP
/// response. Maps the error to an appropriate HTTP status code and constructs
/// a JSON response body. Handle errors that occur during the request processing.
pub async fn handle_error(error: BoxError) -> impl IntoResponse {
    let status = if error.is::<tower::timeout::error::Elapsed>() {
        StatusCode::REQUEST_TIMEOUT
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    };

    let message = error.to_string();
    tracing::error!(?status, %message, "Request failed");

    let body = RestApiResponse::<()>::failure(status.as_u16(), message);

    (status, body)
}
