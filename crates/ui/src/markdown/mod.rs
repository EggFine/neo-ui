// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Markdown, written or still being written: [`Markdown`] draws it, and
//! [`MarkdownState`] holds a text that grows, such as a reply an AI is
//! writing.
//!
//! Headings, paragraphs, lists and task lists, tables, quotes, inline code,
//! code blocks and links, in the look's type and colours, light or dark.
//! Each code block has its language and a button that copies its code.
//!
//! Text from an AI, or from anyone else, is not to be trusted, so by itself
//! a Markdown text does nothing: a link opens only through
//! [`Markdown::on_link_click`], whose app decides (asking first, say); an
//! image is never loaded, and shows as its alternative text; raw HTML shows
//! as the text it is written as.

mod state;
#[cfg(test)]
mod tests;

pub use state::MarkdownState;

use std::rc::Rc;
use std::sync::LazyLock;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::text::CodeBlock;
use gpui_kit::component::text::{MarkdownExtensions, TextView, TextViewStyle};
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CONTROL_2XS, TypeScale as _};

use crate::{CopyButton, Tooltip, ui_text};

/// How far in from a code block's top right corner the kit puts what is
/// drawn there (its `top_2`, `right_2`).
const CODE_HEADER_INSET: Rems = Rems(0.5);

/// The parser's options: raw HTML is the text it is written as. One value,
/// so a frame that hands it over again parses nothing again.
static EXTENSIONS: LazyLock<MarkdownExtensions> =
    LazyLock::new(|| MarkdownExtensions::default().raw_html(false));

type LinkHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// What a [`Markdown`] draws: a text, or the text of a state.
enum Source {
    Text { id: ElementId, text: SharedString },
    Stream(Entity<MarkdownState>),
}

/// The handler a frame gave its links: the kit's link callbacks have to be
/// shareable between threads, and an app's handler need not be.
struct Links(Option<LinkHandler>);

/// Markdown text, drawn in the look's body size and colours.
///
/// A text that is written already, such as a message in a history or a
/// help page, is [`Markdown::new`]; one still being written, a reply coming
/// in, is [`Markdown::stream`] on a [`MarkdownState`]:
///
/// ```ignore
/// Markdown::new("release-notes", notes.clone())
///     .on_link_click(|url, _, cx| cx.open_url(url))
///
/// Markdown::stream(&self.reply).max_lines(6)
/// ```
///
/// Each code block has its language, when its fence names one, and a
/// button that copies its code exactly ([`Self::code_actions`]). Links do
/// nothing until [`Self::on_link_click`] says what they do; the pointer
/// resting on one shows where it goes. Images are not loaded: each shows as
/// its alternative text. Raw HTML shows as the text it is written as. A
/// table keeps each cell on one line, and scrolls sideways when it is wider
/// than the text.
///
/// The text takes the theme's colours, not the colour of what it sits on,
/// and a screen reader reads it as a document.
#[derive(IntoElement)]
pub struct Markdown {
    source: Source,
    on_link_click: Option<LinkHandler>,
    code_actions: bool,
    selectable: bool,
    max_lines: Option<usize>,
    style: StyleRefinement,
}

impl Markdown {
    /// `text`, a Markdown text that is complete.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self::with(Source::Text {
            id: id.into(),
            text: text.into(),
        })
    }

    /// The text of `state`, drawn as it grows: what is pushed shows the next
    /// time the window draws.
    pub fn stream(state: &Entity<MarkdownState>) -> Self {
        Self::with(Source::Stream(state.clone()))
    }

    fn with(source: Source) -> Self {
        Self {
            source,
            on_link_click: None,
            code_actions: true,
            selectable: true,
            max_lines: None,
            style: StyleRefinement::default(),
        }
    }

    /// What a click on a link does, with where the link goes. Without one, a
    /// link does nothing.
    pub fn on_link_click(
        mut self,
        on_link_click: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_link_click = Some(Rc::new(on_link_click));
        self
    }

    /// Whether each code block has its language and a copy button, default
    /// true. Without them a code block still says its language, quietly in
    /// its corner.
    pub fn code_actions(mut self, code_actions: bool) -> Self {
        self.code_actions = code_actions;
        self
    }

    /// Whether the text can be selected and copied, default true.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Shows at most `lines` lines of body text, for a text shown short, as
    /// in a list of earlier replies. A line is never cut in half.
    pub fn max_lines(mut self, lines: usize) -> Self {
        self.max_lines = Some(lines);
        self
    }
}

impl Styled for Markdown {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Markdown {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (key, view) = match self.source {
            Source::Text { id, text } => (id.clone(), TextView::markdown(id, text)),
            Source::Stream(state) => {
                // What was pushed since the last frame goes over now, in one piece.
                if state.update(cx, |state, cx| state.flush(cx)) {
                    window.request_animation_frame();
                }
                let view = TextView::new(state.read(cx).view());
                (ElementId::from(("neo-markdown", state.entity_id())), view)
            }
        };
        let links = window.use_keyed_state((key, "neo-markdown-links"), cx, |_, _| Links(None));
        links.update(cx, |links, _| links.0 = self.on_link_click);
        let links = links.downgrade();

        let mut view = view
            .markdown_extensions(EXTENSIONS.clone())
            .image_source(|_| no_image())
            .on_link_click(move |url, _, window, cx| {
                let handler = links.upgrade().and_then(|links| links.read(cx).0.clone());
                if let Some(handler) = handler {
                    handler(url, window, cx);
                }
            })
            .link_tooltip(|url, window, cx| Tooltip::new(url.clone()).build(window, cx))
            .selectable(self.selectable)
            // Inline code's box spans the line's ascent and descent, not only
            // the capitals' height, which with some fonts left it under the
            // lower half of the letters.
            .inline_code_style(StyleRefinement::default().py_0())
            .text_size(BODY);
        // A table keeps each cell on one line and scrolls sideways when it
        // is wider than the text. The kit measures a column by its widest
        // cell's shaped text but wraps a cell by other widths, so a cell left
        // to wrap breaks its last word in a column measured for it. Its
        // padding is said outright: unset, the kit counts it as 24 pixels,
        // which `px_3` is only at a 16-pixel rem.
        let mut table = StyleRefinement::default();
        table.overflow.x = Some(Overflow::Scroll);
        let cell = StyleRefinement::default().px_3().whitespace_nowrap();
        let mut style = TextViewStyle::default().table(table).table_cell(cell);
        if self.code_actions {
            // Room above the code for the language and the copy button.
            let header = Rems(CONTROL_2XS.0 + CODE_HEADER_INSET.0 * 2.);
            style = style.code_block(StyleRefinement::default().pt(header));
            view = view.code_block_actions(code_header);
        }
        // Folded onto the theme's own, so the colours stay the theme's.
        view = view.style(style);
        if let Some(lines) = self.max_lines {
            view = view.max_lines(lines);
        }
        Styled::style(&mut view).refine(&self.style);
        view
    }
}

/// What an image in the text loads: nothing. It shows as its alternative
/// text, as an image that could not be had does.
fn no_image() -> ImageSource {
    ImageSource::from(|_: &mut Window, _: &mut App| {
        Some(Err(ImageCacheError::Asset(
            "images in Markdown are not loaded".into(),
        )))
    })
}

/// The top of a code block: its language, when its fence names one, and a
/// button that copies its code.
fn code_header(block: &CodeBlock, _: &mut Window, cx: &mut App) -> Div {
    let copy = ui_text!("markdown.copy_code");
    let muted = cx.theme().muted_foreground;
    h_flex()
        .items_center()
        .gap_1()
        .when_some(
            block.lang().filter(|lang| !lang.is_empty()),
            |this, lang| {
                this.child(
                    div()
                        .id("code-language")
                        .test_support()
                        .role(Role::Label)
                        .aria_label(lang.clone())
                        .px_1()
                        .text_caption()
                        .text_color(muted)
                        .child(lang),
                )
            },
        )
        .child(
            CopyButton::new("copy-code", block.code())
                .tooltip(copy.clone())
                .accessibility_label(copy)
                .size(CONTROL_2XS),
        )
}
