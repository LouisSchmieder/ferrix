//! The exported website: every example at its address, and every address in it relative, so that
//! it also works below a path such as `/ferrix/`.

#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::string_slice
)]

use std::fs;
use std::path::{Path, PathBuf};

use ferrix_design_book::examples::components;
use ferrix_design_book::export;

/// A directory like the one that cargo-leptos writes. Each test needs a name of its own.
fn built_assets(test: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(test);
    let _ = fs::remove_dir_all(&directory);
    let assets = directory.join("pkg");
    fs::create_dir_all(&assets).expect("a directory");
    for file in ["ferrix.css", "ferrix.js", "ferrix.wasm", "ferrix.d.ts"] {
        fs::write(assets.join(file), file).expect("a file");
    }
    assets
}

fn exported(test: &str) -> PathBuf {
    let assets = built_assets(test);
    let output = assets.with_file_name("site");
    export(&assets, &output).expect("an exported website");
    output
}

/// The values of an attribute, such as `href`, in the order of the page.
fn attribute_values<'a>(page: &'a str, attribute: &str) -> Vec<&'a str> {
    let start = format!(" {attribute}=\"");
    page.match_indices(&start)
        .map(|(index, _)| {
            let value = &page[index + start.len()..];
            &value[..value.find('"').expect("a closing quote")]
        })
        .collect()
}

/// The arguments with which the script that starts the islands is called, without quotes.
fn island_script_arguments(page: &str) -> Vec<&str> {
    let script = &page[page
        .find("<script type=\"module\"")
        .expect("the island script")..];
    let script = &script[..script.find("</script>").expect("the end of the script")];
    // The script defines a function and calls it in its last line.
    let start = script.rfind('(').expect("the call of the function") + 1;
    let end = script.rfind(')').expect("the end of the call");
    script[start..end]
        .split(',')
        .map(|argument| argument.trim().trim_matches('"'))
        .collect()
}

/// The file that a relative address on the page leads to, as a static web server finds it.
fn target(page: &Path, address: &str) -> PathBuf {
    assert!(
        !address.starts_with('/') && !address.contains("://"),
        "{address} in {page:?} is not relative"
    );
    let path = address.split('#').next().unwrap_or_default();
    let target = page.parent().expect("a directory").join(path);
    if path.is_empty() || path.ends_with('/') {
        target.join("index.html")
    } else {
        target
    }
}

fn pages(output: &Path) -> Vec<PathBuf> {
    let mut pages = vec![output.join("index.html")];
    for component in components() {
        for example in &component.examples {
            pages.push(output.join(component.address(example)).join("index.html"));
        }
    }
    pages
}

#[test]
fn every_example_has_a_page_at_its_address() {
    let output = exported("addresses");

    for page in pages(&output) {
        assert!(page.is_file(), "{page:?} is missing");
    }
}

#[test]
fn addresses_are_made_of_component_and_example() {
    let output = exported("scheme");

    // Screenshot comparisons rely on this address.
    assert!(output.join("button/primary/index.html").is_file());
}

#[test]
fn the_overview_shows_every_example() {
    let output = exported("overview");
    let overview = fs::read_to_string(output.join("index.html")).expect("the overview");

    for component in components() {
        for example in &component.examples {
            let link = format!("href=\"{}\"", component.address(example));
            assert!(overview.contains(&link), "the overview lacks {link}");
        }
    }
}

#[test]
fn every_address_on_every_page_leads_to_a_file() {
    let output = exported("relative");

    for page in pages(&output) {
        let html = fs::read_to_string(&page).expect("a page");
        let mut addresses = attribute_values(&html, "href");
        addresses.extend(attribute_values(&html, "src"));
        assert!(!addresses.is_empty(), "{page:?} has no addresses");
        for address in addresses {
            let target = target(&page, address);
            assert!(target.is_file(), "{address} in {page:?} leads to nothing");
        }
    }
}

#[test]
fn every_page_starts_the_islands_from_the_copied_wasm() {
    let output = exported("islands");

    for page in pages(&output) {
        let html = fs::read_to_string(&page).expect("a page");
        assert!(html.contains("<leptos-island"), "{page:?} has no island");
        let arguments = island_script_arguments(&html);
        let [root, directory, javascript, wasm, ..] = arguments[..] else {
            panic!("unexpected arguments {arguments:?} in {page:?}");
        };
        for file in [format!("{javascript}.js"), format!("{wasm}.wasm")] {
            let address = format!("{root}/{directory}/{file}");
            assert!(
                target(&page, &address).is_file(),
                "{address} in {page:?} leads to nothing"
            );
        }
    }
}

#[test]
fn missing_assets_are_named_with_the_command_that_builds_them() {
    let assets = built_assets("missing");
    fs::remove_file(assets.join("ferrix.wasm")).expect("a file");

    let error = export(&assets, &assets.with_file_name("site"))
        .expect_err("an error")
        .to_string();

    assert!(error.contains("ferrix.wasm"), "{error}");
    assert!(error.contains("scripts/build-design-book"), "{error}");
}

/// Every file below `directory`, relative to `root`.
fn files(root: &Path, directory: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory).expect("a directory") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            found.extend(files(root, &path));
        } else {
            found.push(path.strip_prefix(root).expect("a file below").to_owned());
        }
    }
    found
}

#[test]
fn the_website_contains_nothing_but_the_pages_and_their_assets() {
    let output = exported("contents");

    // GitHub Pages publishes the whole directory.
    let mut expected: Vec<PathBuf> = [
        "assets/design-book.css",
        "assets/ferrix.css",
        "assets/ferrix.js",
        "assets/ferrix.wasm",
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect();
    expected.extend(
        pages(&output)
            .iter()
            .map(|page| page.strip_prefix(&output).expect("a page below").to_owned()),
    );
    expected.sort();
    let mut actual = files(&output, &output);
    actual.sort();

    assert_eq!(actual, expected);
}
