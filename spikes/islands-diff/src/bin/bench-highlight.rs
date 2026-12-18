//! Highlights both versions of every test file on one thread and prints the times as JSON.
//! Usage: bench-highlight <runs>. The first run of each diff includes what is compiled on first use.

use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    time::Instant,
};

use islands_diff::{diff, highlight};
use serde::Serialize;

#[derive(Serialize)]
struct Report {
    highlighter: &'static str,
    load_ms: f64,
    diffs: BTreeMap<&'static str, Diff>,
}

#[derive(Serialize, Default)]
struct Diff {
    first_ms: f64,
    runs_ms: Vec<f64>,
    /// Median of `runs_ms` for the slowest file, one version.
    slowest_file_ms: f64,
    slowest_file: String,
    html_bytes: usize,
    by_extension: BTreeMap<String, Language>,
}

#[derive(Serialize, Default)]
struct Language {
    files: usize,
    bytes: usize,
    lines: usize,
    /// Lines with code, and how many of them have at least one coloured token.
    code_lines: usize,
    coloured_lines: usize,
    tokens: usize,
    /// Sum over the files of the median time of each.
    sum_of_medians_ms: f64,
}

fn main() {
    let runs: usize = env::args().nth(1).unwrap().parse().unwrap();
    let started = Instant::now();
    highlight::load();
    let mut report = Report {
        highlighter: highlight::NAME,
        load_ms: ms(started),
        diffs: BTreeMap::new(),
    };
    for name in ["multi", "single"] {
        report.diffs.insert(name, measure(&Path::new("testdata").join(name), runs));
    }
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

fn measure(dir: &Path, runs: usize) -> Diff {
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    for side in ["before", "after"] {
        let root = dir.join(side);
        let mut paths = BTreeSet::new();
        diff::collect(&root, &root, &mut paths);
        files.extend(paths.into_iter().map(|path| {
            let text = fs::read_to_string(root.join(&path)).unwrap();
            (path, text)
        }));
    }

    let mut result = Diff::default();
    let mut times = vec![Vec::new(); files.len()];
    for run in 0..=runs {
        let started = Instant::now();
        for (index, (path, text)) in files.iter().enumerate() {
            let started = Instant::now();
            let _lines = highlight::highlight(path, text);
            if run > 0 {
                times[index].push(ms(started));
            }
        }
        if run == 0 {
            result.first_ms = ms(started);
        } else {
            result.runs_ms.push(ms(started));
        }
    }

    for ((path, text), times) in files.iter().zip(times) {
        let time = median(times);
        if time > result.slowest_file_ms {
            result.slowest_file_ms = time;
            result.slowest_file = path.display().to_string();
        }
        let extension = path.extension().unwrap().to_str().unwrap();
        let language = result.by_extension.entry(extension.to_owned()).or_default();
        language.files += 1;
        language.bytes += text.len();
        language.sum_of_medians_ms += time;
        let html = highlight::highlight(path, text);
        assert_eq!(html.len(), text.lines().count(), "{path:?}");
        for (html, line) in html.iter().zip(text.lines()) {
            assert_eq!(plain(html), line.trim_end_matches('\r'), "{path:?}");
            let tokens = html.matches("<b class=").count();
            result.html_bytes += html.len();
            language.lines += 1;
            language.code_lines += usize::from(!line.trim().is_empty());
            language.coloured_lines += usize::from(tokens > 0);
            language.tokens += tokens;
        }
    }
    result
}

/// The code without the tags of the highlighter, to check that nothing got lost.
fn plain(html: &str) -> String {
    let mut text = String::new();
    let mut tag = false;
    for char in html.chars() {
        match char {
            '<' => tag = true,
            '>' => tag = false,
            char if !tag => text.push(char),
            _ => {}
        }
    }
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

fn ms(started: Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1000.0
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}
