use leptos::prelude::*;

#[cfg(feature = "ssr")]
pub use page::{Variant, page};

#[component]
fn CommentBox(label: String, on_close: impl Fn() + Clone + 'static) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let cancel = on_close.clone();
    view! {
        <form class="box" on:submit=move |event| { event.prevent_default(); on_close(); }>
            <label>{label}<textarea autofocus prop:value=text on:input=move |event| text.set(event_target_value(&event))/></label>
            <button type="submit" disabled=move || text.read().trim().is_empty()>"Comment"</button>
            <button type="button" on:click=move |_| cancel()>"Cancel"</button>
        </form>
    }
}

/// Variant A: one island per line. The code next to it stays plain HTML, which is the
/// cheapest form of this variant.
#[cfg(feature = "variant-a")]
#[island]
pub fn LineComment(file: u32, line: String) -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <button class="c" aria-label="Comment" on:click=move |_| open.set(true)>"+"</button>
        {move || {
            let label = format!("File {file}, line {line}");
            open.get().then(|| view! { <CommentBox label on_close=move || open.set(false)/> })
        }}
    }
}

/// Variant B: one island around the whole diff. Clicks are delegated and the comment box is
/// mounted into the line.
#[cfg(feature = "variant-b")]
#[island]
pub fn DiffComments(children: Children) -> impl IntoView {
    use leptos::{mount::mount_to, wasm_bindgen::JsCast, web_sys};
    use std::{any::Any, cell::RefCell, rc::Rc};

    let open = move |event: web_sys::MouseEvent| {
        let Some(button) = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
            .and_then(|target| target.closest("button.c").ok().flatten())
        else {
            return;
        };
        let Some(row) = button
            .parent_element()
            .and_then(|row| row.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        if row.query_selector(".box").ok().flatten().is_some() {
            return;
        }
        let file = row.closest(".f").ok().flatten().and_then(|file| file.get_attribute("data-file"));
        let line = row.get_attribute("data-line");
        let label = format!("File {}, line {}", file.unwrap_or_default(), line.unwrap_or_default());

        let handle = Rc::new(RefCell::new(None::<Box<dyn Any>>));
        let on_close = {
            let handle = handle.clone();
            move || {
                // After the handler, because this removes the handler itself.
                let handle = handle.clone();
                queue_microtask(move || drop(handle.take()));
            }
        };
        let mounted = mount_to(row, move || view! { <CommentBox label on_close/> });
        *handle.borrow_mut() = Some(Box::new(mounted));
    };

    view! { <div on:click=open>{children()}</div> }
}

#[cfg(feature = "ssr")]
mod page {
    use std::sync::Arc;

    use leptos::{config::LeptosOptions, prelude::*};
    use similar::ChangeTag;

    use super::{DiffComments, LineComment};
    use crate::diff::{File, Line};

    #[derive(Clone, Copy, PartialEq)]
    pub enum Variant {
        A,
        B,
    }

    const CSS: &str = "body{margin:0;font:13px sans-serif}h2{font-size:14px;margin:16px 8px 4px}\
        .h{border-top:1px solid #ccc}\
        .l{display:grid;grid-template-columns:24px 48px 48px 1fr;line-height:20px;font-family:monospace}\
        .l i{color:#777;text-align:right;padding-right:8px;font-style:normal;user-select:none}\
        .l code{white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}.l code b{font-weight:normal}\
        .a{background:#e6ffec}.d{background:#ffebe9}leptos-island,leptos-children{display:contents}\
        .c{border:0;padding:0;background:#06c;color:#fff;opacity:.15}.l:hover .c{opacity:1}\
        .box{grid-column:1/-1;order:1;padding:8px;background:#fff;font-family:sans-serif}\
        .box textarea{display:block;width:100%;height:80px;box-sizing:border-box}";

    pub fn page(variant: Variant, files: Arc<Vec<File>>, lazy: bool) -> impl IntoView {
        let name = if variant == Variant::A { "a" } else { "b" };
        let options = LeptosOptions::builder().output_name(name).site_root("site").build();
        // The browser skips layout and painting of hunks outside the viewport.
        let lazy_css = if lazy { ".h{content-visibility:auto}" } else { "" };
        view! {
            <!DOCTYPE html>
            <html lang="en">
                <head>
                    <meta charset="utf-8"/>
                    <link rel="icon" href="data:,"/>
                    <title>"Islands spike"</title>
                    <style>{format!("{CSS}{}{lazy_css}", crate::highlight::css())}</style>
                    <HydrationScripts options islands=true/>
                </head>
                <body>
                    {match variant {
                        Variant::A => view! { <div>{diff_view(variant, &files, lazy)}</div> }.into_any(),
                        Variant::B => {
                            view! { <DiffComments>{diff_view(variant, &files, lazy)}</DiffComments> }
                                .into_any()
                        }
                    }}
                </body>
            </html>
        }
    }

    fn diff_view(variant: Variant, files: &[File], lazy: bool) -> impl IntoView + use<> {
        files
            .iter()
            .enumerate()
            .map(|(index, file)| {
                let hunks = file
                    .hunks
                    .iter()
                    // Blocks of 50 lines, so that scrolling to a long hunk does not render all of it.
                    .flat_map(|hunk| hunk.chunks(if lazy { 50 } else { usize::MAX }))
                    .enumerate()
                    .map(|(hunk_index, hunk)| {
                        let style = lazy
                            .then(|| format!("contain-intrinsic-size:auto {}px", hunk.len() * 20));
                        let lines = hunk
                            .iter()
                            .enumerate()
                            .map(|(row, line)| {
                                let first = index == 0 && hunk_index == 0 && row == 0;
                                line_view(variant, index as u32, first, line)
                            })
                            .collect_view();
                        view! { <section class="h" style=style>{lines}</section> }
                    })
                    .collect_view();
                view! {
                    <article class="f" data-file=index>
                        <h2>{file.path.clone()}</h2>
                        {hunks}
                    </article>
                }
            })
            .collect_view()
    }

    fn line_view(variant: Variant, file: u32, first: bool, line: &Line) -> impl IntoView + use<> {
        let class = match line.tag {
            ChangeTag::Equal => "l",
            ChangeTag::Delete => "l d",
            ChangeTag::Insert => "l a",
        };
        let id = match (line.old, line.new) {
            (_, Some(new)) => format!("n{new}"),
            (Some(old), None) => format!("o{old}"),
            (None, None) => String::new(),
        };
        let button = match variant {
            Variant::A => view! { <LineComment file line=id.clone()/> }.into_any(),
            Variant::B => view! { <button class="c" aria-label="Comment">"+"</button> }.into_any(),
        };
        // Lets the browser report when the first line was painted.
        let html = if first {
            format!("<div elementtiming=first>{}</div>", line.html)
        } else {
            line.html.clone()
        };
        view! {
            <div class=class data-line=id>
                {button}
                <i>{line.old}</i>
                <i>{line.new}</i>
                <code inner_html=html></code>
            </div>
        }
    }
}
