//! GET requests through the browser's `fetch`.

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

#[derive(Debug, PartialEq, Eq)]
pub enum HttpError {
    /// 404, or 410 (gone for good).
    NotFound,
}

/// Fetches `url` and returns the response body as text.
pub async fn get_text(url: &str) -> Result<String, HttpError> {
    let window = web_sys::window().unwrap();
    let response: Response = JsFuture::from(window.fetch_with_str(url))
        .await
        .unwrap()
        .dyn_into()
        .unwrap();
    match response.status() {
        404 | 410 => return Err(HttpError::NotFound),
        _ => {}
    }
    let text = JsFuture::from(response.text().unwrap()).await.unwrap();
    Ok(text.as_string().unwrap())
}
