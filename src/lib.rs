pub mod app;
pub mod components;
pub mod data;
pub mod pages;
pub mod server;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(|| leptos::view! { <app::App /> });
}
