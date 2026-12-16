//! GET requests through the browser's `fetch`.

use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

#[derive(Debug, PartialEq, Eq)]
pub enum HttpError {
    /// 404, or 410 (gone for good).
    NotFound,
    /// The request never got a response (offline, DNS, CORS).
    Network(String),
    /// Any other non-2xx status, e.g. 429 when rate limited.
    Status(u16),
}

/// Fetches `url` and returns the response body as text.
pub async fn get_text(url: &str) -> Result<String, HttpError> {
    let network = |err: JsValue| HttpError::Network(format!("{err:?}"));
    let window = web_sys::window().ok_or_else(|| HttpError::Network("no window".into()))?;
    let response: Response = JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(network)?
        .dyn_into()
        .map_err(network)?;
    match response.status() {
        200..=299 => {}
        404 | 410 => return Err(HttpError::NotFound),
        status => return Err(HttpError::Status(status)),
    }
    let text = JsFuture::from(response.text().map_err(network)?)
        .await
        .map_err(network)?;
    text.as_string()
        .ok_or_else(|| HttpError::Network("body is not text".into()))
}
