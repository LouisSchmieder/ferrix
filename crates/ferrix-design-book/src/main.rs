//! Exports the design book to `target/design-book`. `scripts/build-design-book` builds the assets
//! first and then runs this.

use std::path::Path;
use std::process::ExitCode;
use std::{fs, io};

const BUILT_ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/site/pkg");
const OUTPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/design-book");

fn main() -> ExitCode {
    let output = Path::new(OUTPUT);
    // Pages of examples that no longer exist would otherwise stay.
    if let Err(error) = fs::remove_dir_all(output)
        && error.kind() != io::ErrorKind::NotFound
    {
        eprintln!("cannot remove {}: {error}", output.display());
        return ExitCode::FAILURE;
    }
    match ferrix_design_book::export(Path::new(BUILT_ASSETS), output) {
        Ok(()) => {
            println!("The design book is in {}", output.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
