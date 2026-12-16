//! GET requests through the browser's `fetch`.

use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

#[derive(Debug, PartialEq, Eq)]
pub enum HttpError {}

/// Fetches `url` and returns the response body as text.
pub async fn get_text(url: &str) -> Result<String, HttpError> {
    let window = web_sys::window().unwrap();
    let response: Response = JsFuture::from(window.fetch_with_str(url))
        .await
        .unwrap()
        .dyn_into()
        .unwrap();
    let text = JsFuture::from(response.text().unwrap()).await.unwrap();
    Ok(text.as_string().unwrap())
}
