use axum::extract::rejection::JsonRejection;
use axum::extract::FromRequest;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::de::DeserializeOwned;

use crate::core::compatibility::error_response::FireflyErrorResponse;

/// Wrapper around Axum's [`Json`] extractor that returns `application/json`
/// error responses (instead of Axum's default `text/plain`) when the request
/// body cannot be parsed as JSON.
///
/// Axum's built-in `Json` extractor rejects with `JsonRejection`, whose default
/// `IntoResponse` impl serializes the error as `text/plain`. Schemathesis'
/// `ST105 Undocumented Content-Type` check flags `text/plain` responses that
/// the OpenAPI schema does not document, so we wrap the rejection and always
/// emit `application/json`.
#[derive(Debug, Clone, Copy, Default)]
pub struct CustomJson<T>(pub T);

impl<T, S> FromRequest<S> for CustomJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = CustomJsonRejection;

    async fn from_request(
        req: axum::http::Request<axum::body::Body>,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(CustomJsonRejection::Json)?;
        Ok(CustomJson(value))
    }
}

/// Error rejection for [`CustomJson`].
#[derive(Debug)]
pub enum CustomJsonRejection {
    Json(JsonRejection),
}

impl From<JsonRejection> for CustomJsonRejection {
    fn from(rejection: JsonRejection) -> Self {
        CustomJsonRejection::Json(rejection)
    }
}

impl IntoResponse for CustomJsonRejection {
    fn into_response(self) -> Response {
        let message = match self {
            CustomJsonRejection::Json(rejection) => rejection.to_string(),
        };

        let body = FireflyErrorResponse {
            message: "The given data was invalid.".to_string(),
            errors: std::collections::HashMap::from([("body".to_string(), vec![message])]),
        };

        (StatusCode::BAD_REQUEST, axum::Json(body)).into_response()
    }
}

impl<T> std::ops::Deref for CustomJson<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> std::ops::DerefMut for CustomJson<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T> From<T> for CustomJson<T> {
    fn from(inner: T) -> Self {
        CustomJson(inner)
    }
}
