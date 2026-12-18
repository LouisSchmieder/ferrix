//! One implementation per highlighter, selected by a feature. All of them take a whole file,
//! because the state at a line depends on the lines above it, and return the HTML of every line.

use std::path::Path;

pub use engine::{NAME, css, highlight, load};

fn push_token(class: &str, token: &str, html: &mut String) {
    html.push_str("<b class=");
    html.push_str(class);
    html.push('>');
    escape(token, html);
    html.push_str("</b>");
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

fn trim_line_end(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

#[cfg(any(feature = "syntect-onig", feature = "syntect-fancy"))]
mod engine {
    use std::{
        collections::HashMap,
        sync::{LazyLock, Mutex},
    };

    use syntect::{
        easy::HighlightLines,
        highlighting::{Color, FontStyle, Theme},
        parsing::SyntaxSet,
    };

    use super::*;

    pub const NAME: &str = if cfg!(feature = "syntect-onig") { "syntect-onig" } else { "syntect-fancy" };

    static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);
    static THEME: LazyLock<Theme> = LazyLock::new(|| {
        two_face::theme::extra()
            .get(two_face::theme::EmbeddedThemeName::InspiredGithub)
            .clone()
    });

    /// Short class names instead of inline styles, as a real page would use them.
    static CLASSES: LazyLock<Mutex<HashMap<(Color, FontStyle), usize>>> =
        LazyLock::new(Default::default);

    pub fn load() {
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

    pub fn highlight(path: &Path, text: &str) -> Vec<String> {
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
                    let token = trim_line_end(token);
                    let plain = Some(style.foreground) == default && style.font_style.is_empty();
                    if plain || token.trim().is_empty() {
                        escape(token, &mut html);
                    } else {
                        let mut classes = CLASSES.lock().unwrap();
                        let next = classes.len();
                        let id = *classes.entry((style.foreground, style.font_style)).or_insert(next);
                        push_token(&format!("t{id}"), token, &mut html);
                    }
                }
                html
            })
            .collect()
    }
}

#[cfg(feature = "arborium-few")]
mod engine {
    use std::sync::{Arc, LazyLock};

    use arborium::{GrammarStore, Highlighter};
    use arborium_highlight::spans_to_flat_tokens;

    use super::*;

    pub const NAME: &str = if cfg!(feature = "arborium-all") {
        "arborium-all"
    } else if cfg!(feature = "arborium-common") {
        "arborium-common"
    } else {
        "arborium-few"
    };

    /// Compiles each grammar on first use and shares it between requests.
    static GRAMMARS: LazyLock<Arc<GrammarStore>> = LazyLock::new(Default::default);

    pub fn load() {
        LazyLock::force(&GRAMMARS);
    }

    /// Roughly the colours of the `syntect` theme. Like there, tokens in the default colour, such
    /// as punctuation and variables, get no tag.
    const COLORS: [(&str, &str); 14] = [
        ("at", "795da3"),
        ("c", "969896"),
        ("co", "0086b3"),
        ("cr", "0086b3"),
        ("f", "795da3"),
        ("k", "a71d5d"),
        ("l", "a71d5d"),
        ("m", "795da3"),
        ("n", "0086b3"),
        ("o", "a71d5d"),
        ("pr", "63a35c"),
        ("s", "183691"),
        ("t", "0086b3"),
        ("tg", "63a35c"),
    ];

    pub fn css() -> String {
        COLORS.map(|(tag, color)| format!("b.{tag}{{color:#{color}}}")).concat()
    }

    pub fn highlight(path: &Path, text: &str) -> Vec<String> {
        let language = arborium::detect_language(path.to_str().unwrap());
        let tokens = match language {
            Some(language) => {
                let mut highlighter = Highlighter::with_store(GRAMMARS.clone());
                let spans = highlighter.highlight_spans(language, text).unwrap();
                spans_to_flat_tokens(text, spans)
            }
            None => Vec::new(),
        };

        // Tokens are sorted and do not overlap, but can span several lines.
        let mut tokens = tokens.iter().peekable();
        let mut start = 0;
        text.split_inclusive('\n')
            .map(|line| {
                let end = start + trim_line_end(line).len();
                let mut html = String::with_capacity(line.len() * 2);
                let mut position = start;
                while let Some(token) = tokens.peek().filter(|token| (token.start as usize) < end) {
                    let from = position.max(token.start as usize);
                    let to = end.min(token.end as usize);
                    if from < to {
                        escape(&text[position..from], &mut html);
                        let part = &text[from..to];
                        if part.trim().is_empty() || !COLORS.iter().any(|(tag, _)| *tag == token.tag) {
                            escape(part, &mut html);
                        } else {
                            push_token(token.tag, part, &mut html);
                        }
                        position = to;
                    }
                    if token.end as usize > end {
                        break;
                    }
                    tokens.next();
                }
                escape(&text[position..end], &mut html);
                start += line.len();
                html
            })
            .collect()
    }
}

#[cfg(not(any(feature = "syntect-onig", feature = "syntect-fancy", feature = "arborium-few")))]
mod engine {
    use super::*;

    pub const NAME: &str = "none";

    pub fn load() {}

    pub fn css() -> String {
        String::new()
    }

    pub fn highlight(_: &Path, text: &str) -> Vec<String> {
        let html = |line| {
            let mut html = String::new();
            escape(trim_line_end(line), &mut html);
            html
        };
        text.split_inclusive('\n').map(html).collect()
    }
}
