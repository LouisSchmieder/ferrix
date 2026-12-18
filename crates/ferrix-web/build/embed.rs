//! Part of `build.rs`, in a file of its own so that `tests/embed.rs` can use it.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

/// The files of a build and their content types. Anything else would be missing in the binary.
const FILES: [(&str, &str); 3] = [
    ("css", "text/css; charset=utf-8"),
    ("js", "text/javascript; charset=utf-8"),
    ("wasm", "application/wasm"),
];

/// Returns the code of `OUTPUT_NAME` and `ASSETS`.
pub fn embed(directory: &Path) -> Result<String, Box<dyn Error>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        // Type declarations for TypeScript, which browsers do not load.
        if !name.contains(".d.ts") {
            found.insert(name.into_owned(), path);
        }
    }

    // One hash for all files, because Leptos expects the same name for JavaScript and WASM.
    let mut hasher = DefaultHasher::new();
    let mut assets = Vec::new();
    for (extension, content_type) in FILES {
        let mut take = |suffix: &str| {
            let name = format!("ferrix.{extension}{suffix}");
            found
                .remove(&name)
                .ok_or_else(|| format!("{name} is missing"))
        };
        let (content, gzip, brotli) = (take("")?, take(".gz")?, take(".br")?);
        fs::read(&content)?.hash(&mut hasher);
        assets.push((extension, content_type, content, gzip, brotli));
    }
    if let Some(name) = found.keys().next() {
        return Err(format!("{name} is not expected").into());
    }

    let output_name = format!("ferrix.{:016x}", hasher.finish());
    let assets: String = assets
        .into_iter()
        .map(|(extension, content_type, content, gzip, brotli)| {
            format!(
                "Asset {{
                    name: \"{output_name}.{extension}\",
                    content_type: {content_type:?},
                    content: include_bytes!({content:?}),
                    gzip: include_bytes!({gzip:?}),
                    brotli: include_bytes!({brotli:?}),
                }},"
            )
        })
        .collect();
    Ok(format!(
        "pub(crate) const OUTPUT_NAME: &str = \"{output_name}\";
        static ASSETS: &[Asset] = &[{assets}];"
    ))
}
