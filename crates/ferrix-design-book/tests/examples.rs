//! Every component of `ferrix-web` has an example in the design book. Whether the examples show all
//! variants and states is left to review.

#![allow(clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use ferrix_design_book::examples::components;

/// The names of the public components and islands in the module, with those of its submodules.
fn components_in(directory: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(directory).expect("the directory of the components") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            names.extend(components_in(&path));
            continue;
        }
        let source = fs::read_to_string(&path).expect("a source file");
        let file = syn::parse_file(&source).expect("Rust code");
        for item in file.items {
            if let syn::Item::Fn(function) = item {
                let public = matches!(function.vis, syn::Visibility::Public(_));
                let component = function.attrs.iter().any(|attribute| {
                    attribute.path().is_ident("component") || attribute.path().is_ident("island")
                });
                if public && component {
                    names.insert(function.sig.ident.to_string());
                }
            }
        }
    }
    names
}

#[test]
fn every_component_has_an_example() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ferrix-web/src/components");
    let in_source = components_in(&directory);
    assert!(
        !in_source.is_empty(),
        "no components found in {directory:?}"
    );

    let with_examples: BTreeSet<String> = components()
        .into_iter()
        .filter(|component| !component.examples.is_empty())
        .map(|component| component.name.to_owned())
        .collect();
    let missing: Vec<&String> = in_source.difference(&with_examples).collect();

    assert!(
        missing.is_empty(),
        "these components have no example in crates/ferrix-design-book/src/examples.rs: {missing:?}"
    );
}
