pub mod app;
pub mod components;
pub mod models;
pub mod http;

#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn main() {
    leptos::mount_to_body(app::App);
}