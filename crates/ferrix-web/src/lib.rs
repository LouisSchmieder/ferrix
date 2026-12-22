//! The pages of Ferrix, rendered on the server, and their islands, which also compile to WASM.

mod appearance;
mod pages;

#[cfg(feature = "ssr")]
mod assets;
#[cfg(feature = "ssr")]
mod layout;
#[cfg(feature = "ssr")]
mod server;
#[cfg(feature = "ssr")]
mod translations;

#[cfg(feature = "ssr")]
pub use server::router;

/// Called by the script in the page before it starts the islands.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    leptos::mount::hydrate_islands();
}
