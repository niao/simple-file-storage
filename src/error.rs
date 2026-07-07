// src/error.rs
// TODO: AppError и ApiError - два одинаковых типа, зачем оба? оставить один.
// и вообще посмотреть в сторону thiserror: enum + #[from] уберет почти весь map_err-шум
// из хендлеров, останется голый `?` - одна из важных фич Rust))
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    pub message: &'static str,
}

impl AppError {
    pub fn new(status: StatusCode, message: &'static str) -> Self {
        Self { status, message }
    }

    pub fn unauthorized(msg: &'static str) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, msg)
    }

    pub fn forbidden(msg: &'static str) -> Self {
        Self::new(StatusCode::FORBIDDEN, msg)
    }

    pub fn bad_request(msg: &'static str) -> Self {
        Self::new(StatusCode::BAD_REQUEST, msg)
    }
    pub fn too_large() -> Self {
        // TODO: зачем canonical_reason().unwrap(), если можно просто "payload too large"
        // литералом, без unwrap. unwrap() - это прям уже на крайняк используется
        Self::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            StatusCode::PAYLOAD_TOO_LARGE.canonical_reason().unwrap(),
        )
    }

    pub fn not_found(msg: &'static str) -> Self {
        Self::new(StatusCode::NOT_FOUND, msg)
    }

    pub fn internal(msg: &'static str) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, msg)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = Json(json!({
            "error": self.message
        }));
        (self.status, body).into_response()
    }
}

// Удобные типы
pub type Result<T> = std::result::Result<T, AppError>;

// TODO: impl раньше самой структуры - читается странно, обычно struct -> impl -> impl Trait
impl ApiError {
    pub(crate) fn new(status: StatusCode, message: &'static str) -> Self {
        Self { status, message }
    }
}

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = Json(serde_json::json!({
            "error": self.message
        }));
        (self.status, body).into_response()
    }
}
