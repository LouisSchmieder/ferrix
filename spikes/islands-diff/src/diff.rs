//! Reads two directories, computes their diff and highlights it.

use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use similar::{Algorithm, ChangeTag, TextDiff};
use syntect::{
    easy::HighlightLines,
    highlighting::{Color, FontStyle, Theme},
    parsing::SyntaxSet,
};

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

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);
static THEME: LazyLock<Theme> = LazyLock::new(|| {
    two_face::theme::extra()
        .get(two_face::theme::EmbeddedThemeName::InspiredGithub)
        .clone()
});

/// Short class names instead of inline styles, as a real page would use them.
static CLASSES: LazyLock<Mutex<HashMap<(Color, FontStyle), usize>>> =
    LazyLock::new(Default::default);

pub fn load_syntaxes() {
    LazyLock::force(&SYNTAXES);
    LazyLock::force(&THEME);
}

pub fn css() -> String {
    CLASSES
        .lock()
        .unwrap()
        .iter()
        .map(|((color, font), id)| {
            let bold = if font.contains(FontStyle::BOLD) { ";font-weight:bold" } else { "" };
            format!(".t{id}{{color:#{:02x}{:02x}{:02x}{bold}}}", color.r, color.g, color.b)
        })
        .collect()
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

fn collect(root: &Path, dir: &Path, paths: &mut BTreeSet<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(root, &path, paths);
        } else {
            paths.insert(path.strip_prefix(root).unwrap().to_owned());
        }
    }
}

/// The whole file is highlighted, because the state at a line depends on all lines above it.
fn highlight(path: &Path, text: &str) -> Vec<String> {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or_default();
    let syntax = SYNTAXES
        .find_syntax_by_extension(extension)
        .unwrap_or_else(|| SYNTAXES.find_syntax_plain_text());
    let mut highlighter = HighlightLines::new(syntax, &THEME);
    let default = THEME.settings.foreground;

    text.split_inclusive('\n')
        .map(|line| {
            let mut html = String::with_capacity(line.len() * 2);
            for (style, token) in highlighter.highlight_line(line, &SYNTAXES).unwrap() {
                let token = token.trim_end_matches(['\n', '\r']);
                let plain = Some(style.foreground) == default && style.font_style.is_empty();
                if plain || token.trim().is_empty() {
                    escape(token, &mut html);
                } else {
                    let mut classes = CLASSES.lock().unwrap();
                    let next = classes.len();
                    let id = *classes.entry((style.foreground, style.font_style)).or_insert(next);
                    html.push_str(&format!("<b class=t{id}>"));
                    escape(token, &mut html);
                    html.push_str("</b>");
                }
            }
            html
        })
        .collect()
}

fn escape(text: &str, html: &mut String) {
    for char in text.chars() {
        match char {
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '&' => html.push_str("&amp;"),
            char => html.push(char),
        }
    }
}
