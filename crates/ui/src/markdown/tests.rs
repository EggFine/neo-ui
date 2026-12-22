// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Markdown as a reader meets it: what is drawn and what a screen reader
//! hears, a code block's header, a reply coming in, and what a text from
//! someone else cannot make happen.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use gpui_kit::http_client::{AsyncBody, FakeHttpClient, Response};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyElement, AnyWindowHandle, AppContext, Bounds, Context, Entity, IntoElement, Modifiers,
    ParentElement, Render, SharedString, Styled, TestAppContext, VisualTestContext, Window,
    WindowBounds, WindowOptions, div, point, px, size,
};
use neo_look::{Look, Motion};

use super::state::MarkdownState;
use super::{Markdown, state};

type Draw = Box<dyn Fn(&mut Window, &mut Context<Harness>) -> AnyElement>;

/// A view that draws whatever the test hands it, in a wide column.
struct Harness {
    draw: Draw,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(640.)).p_4().child((self.draw)(window, cx))
    }
}

async fn open(
    motion: Motion,
    cx: &mut TestAppContext,
    draw: impl Fn(&mut Window, &mut Context<Harness>) -> AnyElement + 'static,
) -> AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
    });
    open_window(cx, draw).await
}

/// Another window, in the app as it is.
async fn open_window(
    cx: &mut TestAppContext,
    draw: impl Fn(&mut Window, &mut Context<Harness>) -> AnyElement + 'static,
) -> AnyWindowHandle {
    let draw: Draw = Box::new(draw);
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(720.), px(640.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| Harness { draw }),
            )
        })
        .await
        .expect("open test window");
    window
}

/// Draws a few frames, letting the kit's parser answer between them.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..4 {
        cx.update_window(window, |_, window, cx| {
            gpui_kit::base::test_support::begin_frame(window);
            window.render_frame(cx);
        })
        .expect("window is open");
        cx.run_until_parked();
    }
}

/// The text the kit painted in the last frame, run by run.
fn painted(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<String> {
    cx.update_window(window, |_, window, _| {
        gpui_kit::base::test_support::texts(window)
            .into_iter()
            .map(|text| text.text().to_string())
            .collect()
    })
    .expect("window is open")
}

fn shows(window: AnyWindowHandle, cx: &mut TestAppContext, wanted: &str) -> bool {
    painted(window, cx).iter().any(|text| text.contains(wanted))
}

fn label(window: AnyWindowHandle, id: &'static str, cx: &mut TestAppContext) -> Option<String> {
    cx.update_window(window, |_, window, _| {
        window
            .try_find(id)
            .and_then(|found| found.label().map(str::to_string))
    })
    .expect("window is open")
}

/// Where the text run holding `wanted` was painted.
fn painted_at(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    wanted: &str,
) -> Bounds<gpui_kit::Pixels> {
    cx.update_window(window, |_, window, _| {
        gpui_kit::base::test_support::texts(window)
            .into_iter()
            .find(|text| text.text().contains(wanted))
            .map(|text| text.bounds())
            .unwrap_or_else(|| panic!("{wanted:?} is not painted"))
    })
    .expect("window is open")
}

const NOTES: &str = "\
# Release notes

What changed in this release.

- Faster start
- [x] Dark tables

| System | Status |
| ------ | ------ |
| Linux  | Ready  |

Read [the guide](https://example.com/guide) for more.
";

#[gpui_kit::test]
async fn it_draws_headings_lists_tables_and_links_for_eyes_and_screen_readers(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        Markdown::new("notes", NOTES).into_any_element()
    })
    .await;
    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);

    for wanted in [
        "Release notes",
        "Faster start",
        "Dark tables",
        "Linux",
        "Ready",
        "the guide",
    ] {
        assert!(
            shows(window, cx, wanted),
            "{wanted:?} is not drawn: {:?}",
            painted(window, cx)
        );
    }
    // The Markdown syntax itself is not.
    assert!(!shows(window, cx, "# Release"));
    assert!(!shows(window, cx, "](https://"));

    let tree = reader
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree was captured");
    assert!(tree.contains("Document"), "the text is a document: {tree}");
    for wanted in ["Release notes", "Faster start", "Linux", "the guide"] {
        assert!(
            tree.contains(wanted),
            "a screen reader does not hear {wanted:?}: {tree}"
        );
    }
}

const RUST: &str = "Run it:\n\n```rust\nfn main() {\n    println!(\"hi\");\n}\n```\n";

#[gpui_kit::test]
async fn a_code_block_says_its_language_and_copies_exactly_its_code(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        Markdown::new("code", RUST).into_any_element()
    })
    .await;
    settle(window, cx);

    assert_eq!(label(window, "code-language", cx).as_deref(), Some("rust"));
    assert_eq!(label(window, "copy-code", cx).as_deref(), Some("Copy code"));

    cx.update_window(window, |_, window, cx| window.click("copy-code", cx))
        .expect("window is open");
    settle(window, cx);
    let copied = cx
        .update(|cx| cx.read_from_clipboard())
        .and_then(|item| item.text());
    // No fence, no language: the code alone.
    assert_eq!(
        copied.as_deref(),
        Some("fn main() {\n    println!(\"hi\");\n}")
    );
}

/// The language and the copy button sit in the corner of a code block's
/// padding, beside its first line, as an app's own panel of code puts its
/// copy button: the code starts at the padding, and a long line wraps
/// before them instead of running under them.
#[gpui_kit::test]
async fn a_code_blocks_language_and_copy_button_sit_beside_its_first_line(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let long = format!(
        "```typescript\nconst words = [{}];\n```\n",
        "\"word\", ".repeat(24)
    );
    let window = open(Motion::Off, cx, move |_, _| {
        Markdown::new("code", long.clone()).into_any_element()
    })
    .await;
    settle(window, cx);

    let code = painted_at(window, cx, "const words");
    let (copy, language, rem) = cx
        .update_window(window, |_, window, _| {
            (
                window.find("copy-code").bounds(),
                window.find("code-language").bounds(),
                window.rem_size(),
            )
        })
        .expect("window is open");
    let line = super::CODE_LINE.to_pixels(rem);
    assert!(code.size.height > line * 1.5, "the long line wraps");
    assert!(
        code.right() <= language.left(),
        "the code {code:?} stops before the language {language:?}"
    );
    assert!(language.right() <= copy.left());
    let middle = |bounds: Bounds<gpui_kit::Pixels>| bounds.top() + bounds.size.height / 2.;
    let first_line = code.top() + line / 2.;
    assert!(
        (middle(copy) - first_line).abs() <= px(1.),
        "the copy button {copy:?} sits beside the first line, from {}",
        code.top()
    );
    assert!((middle(language) - first_line).abs() <= px(1.));
}

#[gpui_kit::test]
async fn the_copy_button_is_named_in_the_language_of_the_interface(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let window = open(Motion::Off, cx, |_, _| {
        Markdown::new("code", "```\nplain\n```").into_any_element()
    })
    .await;
    settle(window, cx);

    assert_eq!(label(window, "copy-code", cx).as_deref(), Some("复制代码"));
    // A fence that names no language shows none.
    assert_eq!(label(window, "code-language", cx), None);
}

#[gpui_kit::test]
async fn without_code_actions_a_code_block_has_no_copy_button(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        Markdown::new("code", RUST)
            .code_actions(false)
            .into_any_element()
    })
    .await;
    settle(window, cx);

    assert_eq!(label(window, "copy-code", cx), None);
    assert!(shows(window, cx, "println!"));
}

/// A window drawing `reply` as it comes in.
async fn open_reply(
    motion: Motion,
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, Entity<MarkdownState>) {
    let reply = cx.new(MarkdownState::new);
    let drawn = reply.clone();
    let window = open(motion, cx, move |_, _| {
        Markdown::stream(&drawn).into_any_element()
    })
    .await;
    settle(window, cx);
    (window, reply)
}

#[gpui_kit::test]
async fn a_frame_hands_the_kit_what_was_pushed_in_one_piece(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, reply) = open_reply(Motion::Off, cx).await;

    let pieces: Vec<String> = (0..200).map(|n| format!("word{n} ")).collect();
    reply.update(cx, |reply, cx| {
        for piece in &pieces {
            reply.push(piece, cx);
        }
    });
    settle(window, cx);
    assert_eq!(reply.read_with(cx, |reply, _| reply.appends()), 1);
    assert!(shows(window, cx, "word0 word1"));
    assert!(shows(window, cx, "word199"));

    reply.update(cx, |reply, cx| {
        reply.push("and ", cx);
        reply.push("more.", cx);
        reply.finish(cx);
    });
    settle(window, cx);
    assert_eq!(reply.read_with(cx, |reply, _| reply.appends()), 2);
    let all = pieces.concat() + "and more.";
    reply.read_with(cx, |reply, _| {
        assert_eq!(reply.text(), all);
        assert!(!reply.is_streaming());
    });
    assert!(shows(window, cx, "and more."));
}

#[gpui_kit::test]
async fn an_unfinished_code_fence_already_shows_as_a_code_block(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, reply) = open_reply(Motion::Off, cx).await;

    reply.update(cx, |reply, cx| {
        reply.push("Here it is:\n\n```py", cx);
        reply.push("thon\nprint(", cx);
    });
    settle(window, cx);
    assert!(reply.read_with(cx, |reply, _| reply.is_streaming()));
    assert_eq!(
        label(window, "code-language", cx).as_deref(),
        Some("python")
    );
    assert_eq!(label(window, "copy-code", cx).as_deref(), Some("Copy code"));
    assert!(shows(window, cx, "print("));
    assert!(!shows(window, cx, "```"));

    reply.update(cx, |reply, cx| reply.push("\"hi\")\n", cx));
    settle(window, cx);
    assert!(shows(window, cx, "print(\"hi\")"));
}

#[gpui_kit::test]
async fn a_reply_fades_in_while_it_is_written_and_not_after(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, reply) = open_reply(Motion::Full, cx).await;

    reply.update(cx, |reply, cx| reply.push("Thinking it over", cx));
    settle(window, cx);
    assert!(reply.read_with(cx, |reply, _| reply.fades()));

    reply.update(cx, |reply, cx| {
        reply.push(", done.", cx);
        reply.finish(cx);
    });
    settle(window, cx);
    // The last words still come in as the rest did…
    assert!(reply.read_with(cx, |reply, _| reply.fades()));
    cx.executor()
        .advance_clock(state::SETTLE + Duration::from_millis(50));
    settle(window, cx);
    // …and then nothing fades any more.
    assert!(!reply.read_with(cx, |reply, _| reply.fades()));
    assert!(shows(window, cx, "Thinking it over, done."));

    // Starting over shows the new text at once.
    reply.update(cx, |reply, cx| reply.clear(cx));
    settle(window, cx);
    reply.read_with(cx, |reply, _| {
        assert_eq!(reply.text(), "");
        assert!(!reply.fades());
    });
}

#[gpui_kit::test]
async fn with_motion_off_or_reduced_a_reply_does_not_fade(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    for motion in [Motion::Off, Motion::Reduced] {
        let (window, reply) = open_reply(motion, cx).await;
        reply.update(cx, |reply, cx| reply.push("Straight in.", cx));
        settle(window, cx);
        assert!(!reply.read_with(cx, |reply, _| reply.fades()), "{motion:?}");
        assert!(shows(window, cx, "Straight in."));
    }
}

#[gpui_kit::test]
async fn a_link_does_only_what_its_handler_says(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let clicked = Rc::new(RefCell::new(Vec::<SharedString>::new()));
    let seen = clicked.clone();
    let handled = Rc::new(RefCell::new(false));
    let switch = handled.clone();
    let window = open(Motion::Off, cx, move |_, _| {
        let link = Markdown::new("link", "[the guide](https://example.com/guide)");
        let seen = seen.clone();
        if *switch.borrow() {
            link.on_link_click(move |url, _, _| seen.borrow_mut().push(url.clone()))
                .into_any_element()
        } else {
            link.into_any_element()
        }
    })
    .await;
    settle(window, cx);

    let at = painted_at(window, cx, "the guide");
    let on_link = point(at.origin.x + px(4.), at.origin.y + at.size.height / 2.);
    let mut pointer = VisualTestContext::from_window(window, cx);
    pointer.simulate_click(on_link, Modifiers::none());
    settle(window, cx);
    // No handler: nothing is opened.
    assert_eq!(cx.opened_url(), None);

    *handled.borrow_mut() = true;
    cx.update_window(window, |_, window, _| window.refresh())
        .expect("window is open");
    settle(window, cx);
    pointer.simulate_click(on_link, Modifiers::none());
    settle(window, cx);
    // The same click reaches the handler, and still opens nothing by itself.
    assert_eq!(clicked.borrow().as_slice(), ["https://example.com/guide"]);
    assert_eq!(cx.opened_url(), None);
}

#[gpui_kit::test]
async fn raw_html_shows_as_the_text_it_is_written_as(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        Markdown::new("html", "Some <b>bold</b> words.\n\n<div>a block</div>\n").into_any_element()
    })
    .await;
    settle(window, cx);

    assert!(
        shows(window, cx, "<b>bold</b>"),
        "{:?}",
        painted(window, cx)
    );
    assert!(
        shows(window, cx, "<div>a block</div>"),
        "{:?}",
        painted(window, cx)
    );
}

#[gpui_kit::test]
async fn an_image_is_never_requested(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let requests = Arc::new(AtomicUsize::new(0));
    let counted = requests.clone();
    cx.update(|cx| {
        cx.set_http_client(FakeHttpClient::create(move |_| {
            counted.fetch_add(1, Ordering::SeqCst);
            async move { Ok(Response::builder().status(404).body(AsyncBody::default())?) }
        }))
    });
    const PIXEL: &str = "A picture: ![a tracking pixel](https://example.com/pixel.png)\n\n\
                         <img src=\"https://example.com/raw.png\">\n";
    let window = open(Motion::Off, cx, |_, _| {
        div()
            .child(Markdown::new("image", PIXEL))
            .into_any_element()
    })
    .await;
    settle(window, cx);
    assert_eq!(requests.load(Ordering::SeqCst), 0);

    // The kit's own view, left to itself, does ask for it: what is counted
    // above is a request that could have happened.
    let kit = open_window(cx, |_, _| {
        gpui_kit::component::text::TextView::markdown("kit-image", PIXEL).into_any_element()
    })
    .await;
    settle(kit, cx);
    assert!(requests.load(Ordering::SeqCst) > 0);
}

#[gpui_kit::test]
async fn code_is_coloured_only_with_syntax_highlight(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        // The kit installs its highlighter with the theme when the feature
        // turns its `syntect` on, and none without.
        assert_eq!(
            gpui_kit::base::text::TextViewDefaults::global(cx).has_code_block_highlighter(),
            cfg!(feature = "syntax-highlight")
        );
    });
}

#[gpui_kit::test]
async fn a_table_keeps_each_cell_on_one_line(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    // The widest cell of a column is the one the kit's measure of a column
    // would wrap: by its padding at a rem other than 16 pixels, and by the
    // widths it wraps text with.
    const TABLE: &str =
        "| A | Status |\n| --- | --- |\n| Windows 11 home | Shipped |\n| macOS | Testing |\n";
    // Inside text of another size, as on a page that writes its own in
    // smaller type: the table is still measured in the size it is drawn in.
    let window = open(Motion::Off, cx, |_, _| {
        div()
            .text_xs()
            .child(Markdown::new("table", TABLE))
            .into_any_element()
    })
    .await;
    settle(window, cx);
    let one_line = painted_at(window, cx, "macOS").size.height;
    for widest in ["Windows 11 home", "Testing"] {
        assert_eq!(
            painted_at(window, cx, widest).size.height,
            one_line,
            "{widest:?} wraps"
        );
    }
}

/// A table's header row takes the page's tint, as a list's header does, not
/// the kit's neutral grey, and its words stay readable on it.
#[gpui_kit::test]
fn a_table_header_takes_the_looks_tint(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in neo_look::Mode::ALL {
            neo_look::choose(Look::default().with_mode(mode), cx);
            let theme = cx.theme();
            assert_eq!(theme.table_head, theme.muted, "{mode:?}");
            assert_eq!(
                theme.table_head_foreground, theme.muted_foreground,
                "{mode:?}"
            );
        }
    });
}

/// WCAG's contrast between two colours, from 1 to 21.
fn contrast(one: gpui_kit::Hsla, other: gpui_kit::Hsla) -> f32 {
    let luminance = |colour: gpui_kit::Hsla| {
        let rgb = gpui_kit::Rgba::from(colour);
        let lit = |part: f32| {
            if part <= 0.040_45 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lit(rgb.r) + 0.7152 * lit(rgb.g) + 0.0722 * lit(rgb.b)
    };
    let (a, b) = (luminance(one), luminance(other));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Code takes one set of colours, the look's, whether a Markdown code block
/// or an app's own panel of code shows it: comments quiet and slanted, type
/// names in the accent (darker or lighter where it needs to be), and each
/// kind readable on a code block in every look.
#[gpui_kit::test]
fn code_takes_the_looks_colours_readable_in_every_look(cx: &mut TestAppContext) {
    use gpui_kit::FontStyle;
    use gpui_kit::component::ActiveTheme as _;
    use neo_look::{Accent, Mode, Tone};

    let near = |one: gpui_kit::Hsla, other: gpui_kit::Hsla| {
        let (one, other) = (gpui_kit::Rgba::from(one), gpui_kit::Rgba::from(other));
        [one.r - other.r, one.g - other.g, one.b - other.b]
            .iter()
            .all(|part| part.abs() < 0.01)
    };
    cx.update(|cx| {
        gpui_kit::init(cx);
        let mut least = (f32::MAX, String::new());
        let mut faint = Vec::new();
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    let theme = cx.theme();
                    let code = theme.highlight_theme.clone();
                    let what = format!("{mode:?} {accent:?} {tone:?}");
                    let comment = code.style("comment").expect("comments are coloured");
                    assert_eq!(comment.font_style, Some(FontStyle::Italic), "{what}");
                    let quiet = comment.color.expect("a comment has a colour");
                    assert!(near(quiet, theme.muted_foreground), "{what}");
                    // The accent, where it reads on a code block as it is
                    // and has a colour of its own.
                    let kind = code.style("type").and_then(|kind| kind.color);
                    let kind = kind.expect("a type has a colour");
                    if accent != Accent::Mono && contrast(theme.primary, theme.muted) >= 4.5 {
                        assert!(near(kind, theme.primary), "{what}");
                    }
                    for name in ["comment", "string", "number", "keyword", "type", "function"] {
                        let colour = code
                            .style(name)
                            .and_then(|style| style.color)
                            .unwrap_or_else(|| panic!("{name} has a colour, {what}"));
                        let reads = contrast(colour, theme.muted);
                        if reads < least.0 {
                            least = (reads, format!("{name} in {what}"));
                        }
                        if reads < 4.5 {
                            faint.push(format!("{name} {reads:.2}:1 on a code block, {what}"));
                        }
                    }
                    // Names, operators and punctuation are the text's own colour.
                    assert!(code.style("variable").is_none(), "{what}");
                    assert!(code.style("punctuation").is_none(), "{what}");
                }
            }
        }
        eprintln!("faintest code colour {:.2}:1, {}", least.0, least.1);
        assert!(faint.is_empty(), "{}", faint.join("\n"));
    });
}

/// The kit's code editor stands on the page's own colours, not on its own
/// neutral white or black: its ground and text are the page's, its current
/// line the page's quiet tint, a little apart from the ground, and its line
/// numbers the quiet text, readable on the ground in every look.
#[gpui_kit::test]
fn the_code_editor_takes_the_looks_colours(cx: &mut TestAppContext) {
    use gpui_kit::component::ActiveTheme as _;
    use neo_look::{Accent, Mode, Tone};

    cx.update(|cx| {
        gpui_kit::init(cx);
        let (mut line, mut numbers) = ((f32::MAX, f32::MIN), f32::MAX);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    let theme = cx.theme();
                    let editor = &theme.highlight_theme.style;
                    let what = format!("{mode:?} {accent:?} {tone:?}");
                    assert_eq!(editor.editor_background, Some(theme.background), "{what}");
                    assert_eq!(editor.editor_foreground, Some(theme.foreground), "{what}");
                    assert_eq!(editor.editor_active_line, Some(theme.muted), "{what}");
                    assert_eq!(
                        editor.editor_line_number,
                        Some(theme.muted_foreground),
                        "{what}"
                    );
                    assert_eq!(
                        editor.editor_active_line_number,
                        Some(theme.foreground),
                        "{what}"
                    );
                    let apart = contrast(theme.muted, theme.background);
                    line = (line.0.min(apart), line.1.max(apart));
                    assert!(
                        apart > 1.02 && apart < 1.3,
                        "the current line stands {apart:.3}:1 from the ground, {what}"
                    );
                    let reads = contrast(theme.muted_foreground, theme.background);
                    numbers = numbers.min(reads);
                    assert!(reads >= 3., "line numbers read at {reads:.2}:1, {what}");
                }
            }
        }
        eprintln!(
            "current line {:.3}:1 to {:.3}:1 from the ground, line numbers {numbers:.2}:1",
            line.0, line.1
        );
    });
}
