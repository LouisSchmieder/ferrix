//! For the server: generates the translations from `locales/`, and embeds the assets that
//! cargo-leptos built before into release builds.

#[path = "build/embed.rs"]
mod embed;
#[path = "build/translations.rs"]
mod translations;

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

const BUILD_COMMAND: &str = "cargo leptos build --release --precompress";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build/embed.rs");
    println!("cargo::rerun-if-changed=build/translations.rs");
    println!("cargo::rerun-if-changed=locales");
    println!("cargo::rustc-check-cfg=cfg(embedded_assets)");
    // Islands get translated texts as props, so the WASM needs neither.
    if env::var_os("CARGO_FEATURE_SSR").is_none() {
        return Ok(());
    }
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(env::var("OUT_DIR")?);
    // Every profile that inherits from `release` reports `release`.
    let release = env::var("PROFILE")? == "release";
    translations::generate(&manifest.join("locales"), &out, !release)?;
    if !release {
        return Ok(());
    }
    println!("cargo::rustc-cfg=embedded_assets");

    let directory = manifest.join("../../target/site/pkg");
    println!("cargo::rerun-if-changed={}", directory.display());
    let code = embed::embed(&directory).map_err(|error| {
        format!(
            "cannot embed the assets from {}: {error}. Build Ferrix with `{BUILD_COMMAND}`",
            directory.display()
        )
    })?;
    fs::write(out.join("assets.rs"), code)?;
    Ok(())
}
