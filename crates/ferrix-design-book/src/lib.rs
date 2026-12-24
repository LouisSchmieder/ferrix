//! The design book: every component of `ferrix-web` with its variants and states, exported as static
//! files that load the same CSS and WASM as the product. Every address in it is relative, so the
//! website also works below a path such as `/ferrix/`.

pub mod examples;
pub mod foundations;
mod pages;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The directory of the assets on the website.
const ASSETS: &str = "assets";
/// The name that cargo-leptos gives the CSS, JavaScript and WASM; `.cargo/config.toml` sets it.
const OUTPUT_NAME: &str = env!("LEPTOS_OUTPUT_NAME");
/// The styles of the design book itself, after those of the product.
const STYLESHEET: &str = "design-book.css";

/// The command that builds the assets and then the design book.
const BUILD_COMMAND: &str = "scripts/build-design-book";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0} is missing. Build the design book with `{BUILD_COMMAND}`")]
    MissingAsset(PathBuf),
    #[error("cannot copy {from} to {to}: {source}")]
    Copy {
        from: PathBuf,
        to: PathBuf,
        source: io::Error,
    },
    #[error("cannot create {path}: {source}")]
    CreateDirectory { path: PathBuf, source: io::Error },
    #[error("cannot write {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
}

/// Writes the website to `output`, with the CSS, JavaScript and WASM that cargo-leptos built into
/// `assets`. Files in `output` that the website does not contain stay where they are.
pub fn export(assets: &Path, output: &Path) -> Result<(), Error> {
    let directory = output.join(ASSETS);
    create_directory(&directory)?;
    for extension in ["css", "js", "wasm"] {
        let file = format!("{OUTPUT_NAME}.{extension}");
        let from = assets.join(&file);
        if !from.is_file() {
            return Err(Error::MissingAsset(from));
        }
        let to = directory.join(&file);
        fs::copy(&from, &to).map_err(|source| Error::Copy { from, to, source })?;
    }
    write(
        &directory.join(STYLESHEET),
        include_str!("../style/design-book.css"),
    )?;

    let components = examples::components();
    write(&output.join("index.html"), &pages::overview(&components))?;
    for component in &components {
        for example in &component.examples {
            let directory = output.join(component.address(example));
            create_directory(&directory)?;
            write(
                &directory.join("index.html"),
                &pages::example(component, example),
            )?;
        }
    }
    Ok(())
}

fn create_directory(path: &Path) -> Result<(), Error> {
    fs::create_dir_all(path).map_err(|source| Error::CreateDirectory {
        path: path.to_owned(),
        source,
    })
}

fn write(path: &Path, content: &str) -> Result<(), Error> {
    fs::write(path, content).map_err(|source| Error::Write {
        path: path.to_owned(),
        source,
    })
}
