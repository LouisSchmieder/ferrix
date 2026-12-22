//! The page renders on the server; the island `Pipeline` also compiles to WASM.

#[cfg(any(feature = "ssr", feature = "library"))]
include!(concat!(env!("OUT_DIR"), "/i18n/mod.rs"));

pub mod app;

#[cfg(feature = "datagen")]
mod data {
    extern crate alloc;

    include!(concat!(env!("OUT_DIR"), "/baked_data/mod.rs"));

    #[derive(leptos_i18n::custom_provider::IcuDataProvider)]
    pub struct Provider;
    impl_data_provider!(Provider);
}

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    #[cfg(feature = "datagen")]
    leptos_i18n::custom_provider::set_icu_data_provider(data::Provider);
    leptos::mount::hydrate_islands();
}
