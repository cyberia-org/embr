use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    embr_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    embr_core::watchlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn survival_challenge(seed: u32) -> String {
    embr_core::survival_challenge(seed).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    embr_core::channel_meta_json()
}

#[wasm_bindgen]
pub fn channel_url() -> String {
    embr_core::CHANNEL_URL.to_string()
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    embr_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    embr_core::viewport_tier(width).to_string()
}
