//! Reads two directories, computes their diff and highlights it.

use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use similar::{Algorithm, ChangeTag, TextDiff};

use crate::highlight::highlight;

pub struct File {
    pub path: String,
    pub hunks: Vec<Vec<Line>>,
}

pub struct Line {
    pub tag: ChangeTag,
    pub old: Option<u32>,
    pub new: Option<u32>,
    /// Escaped code with highlighting.
    pub html: String,
}

pub fn compute(dir: &Path) -> Vec<File> {
    let (before, after) = (dir.join("before"), dir.join("after"));
    let mut paths = BTreeSet::new();
    collect(&before, &before, &mut paths);
    collect(&after, &after, &mut paths);

    let mut diffing = Duration::ZERO;
    let files = paths
        .into_iter()
        .map(|path| {
            let old = fs::read_to_string(before.join(&path)).unwrap_or_default();
            let new = fs::read_to_string(after.join(&path)).unwrap_or_default();
            let old_html = highlight(&path, &old);
            let new_html = highlight(&path, &new);
            // The default algorithm reports 45,000 instead of 10,000 changed lines for checker.ts.
            let started = Instant::now();
            let diff = TextDiff::configure().algorithm(Algorithm::Histogram).diff_lines(&old, &new);
            diffing += started.elapsed();
            let hunks = diff
                .grouped_ops(3)
                .iter()
                .map(|ops| {
                    ops.iter()
                        .flat_map(|op| diff.iter_changes(op))
                        .map(|change| {
                            let (old, new) = (change.old_index(), change.new_index());
                            let html = match new {
                                Some(index) => new_html[index].clone(),
                                None => old_html[old.unwrap()].clone(),
                            };
                            let number = |index: usize| index as u32 + 1;
                            Line { tag: change.tag(), old: old.map(number), new: new.map(number), html }
                        })
                        .collect()
                })
                .collect();
            File { path: path.display().to_string(), hunks }
        })
        .collect();
    println!("diff without highlighting: {diffing:?}");
    files
}

pub fn collect(root: &Path, dir: &Path, paths: &mut BTreeSet<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(root, &path, paths);
        } else {
            paths.insert(path.strip_prefix(root).unwrap().to_owned());
        }
    }
}
