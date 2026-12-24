//! The pages of Ferrix, rendered on the server, and their islands, which also compile to WASM.

mod appearance;
pub mod components;
mod pages;

#[cfg(feature = "ssr")]
mod assets;
#[cfg(feature = "ssr")]
mod layout;
#[cfg(feature = "ssr")]
mod server;
#[cfg(feature = "ssr")]
mod translations;

// For the design book, which shows the components with the switcher of the product.
#[cfg(feature = "ssr")]
pub use appearance::{AppearanceSwitcher, AppearanceSwitcherTexts, apply_script};
#[cfg(feature = "ssr")]
pub use server::{INVITATION_PATH, router};
#[cfg(feature = "ssr")]
pub use translations::Locale;

/// Called by the script in the page before it starts the islands.
#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    leptos::mount::hydrate_islands();
}
