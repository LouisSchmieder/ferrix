//! Embeds the assets that cargo-leptos built before into release builds of the server.

#[path = "build/embed.rs"]
mod embed;

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

const BUILD_COMMAND: &str = "cargo leptos build --release --precompress";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=build/embed.rs");
    println!("cargo::rustc-check-cfg=cfg(embedded_assets)");
    if env::var_os("CARGO_FEATURE_SSR").is_none() || env::var("PROFILE")? != "release" {
        return Ok(());
    }
    println!("cargo::rustc-cfg=embedded_assets");

    let directory = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?).join("../../target/site/pkg");
    println!("cargo::rerun-if-changed={}", directory.display());
    let code = embed::embed(&directory).map_err(|error| {
        format!(
            "cannot embed the assets from {}: {error}. Build Ferrix with `{BUILD_COMMAND}`",
            directory.display()
        )
    })?;
    fs::write(PathBuf::from(env::var("OUT_DIR")?).join("assets.rs"), code)?;
    Ok(())
}
