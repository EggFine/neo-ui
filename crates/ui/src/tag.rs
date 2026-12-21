// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A word or two set on a small ground: a state, a kind, a count
//! (`badge.tsx`), or one fact among several in a row (the web's fact chips).

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, radius_md, warning as warning_token};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Primary,
    Secondary,
    Warning,
    Destructive,
    Outline,
    Chip,
}

#[derive(IntoElement)]
pub struct Tag {
    look: Look,
    small: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Tag {
    fn of(look: Look) -> Self {
        Self {
            look,
            small: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// A tag on the quiet ground, as most of them are: [`Self::secondary`].
    pub fn new() -> Self {
        Self::secondary()
    }

    /// On the accent: the one that should be seen first.
    pub fn primary() -> Self {
        Self::of(Look::Primary)
    }

    /// On the quiet ground: most of them.
    pub fn secondary() -> Self {
        Self::of(Look::Secondary)
    }

    /// Amber/warning wash from `neo_look::warning(cx)`.
    pub fn warning() -> Self {
        Self::of(Look::Warning)
    }

    /// Red on a wash of red: something went wrong, or cannot be undone.
    pub fn danger() -> Self {
        Self::of(Look::Destructive)
    }

    /// An outline and no ground.
    pub fn outline() -> Self {
        Self::of(Look::Outline)
    }

    /// One fact in a row of them: squarer, on the muted ground, in plain
    /// weight.
    pub fn chip() -> Self {
        Self::of(Look::Chip)
    }

    /// Less room at its sides and a little lower: for inside a row of a list.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

impl Default for Tag {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Tag {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Tag {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Tag {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let warn = warning_token(cx);
        let theme = cx.theme();
        let (ground, text, edge) = match self.look {
            Look::Primary => (theme.primary, theme.primary_foreground, theme.transparent),
            Look::Secondary => (theme.secondary, theme.secondary_foreground, theme.transparent),
            Look::Warning => (
                warn.opacity(if theme.is_dark() { 0.2 } else { 0.1 }),
                warn,
                theme.transparent,
            ),
            Look::Destructive => (
                theme.danger.opacity(if theme.is_dark() { 0.2 } else { 0.1 }),
                theme.danger,
                theme.transparent,
            ),
            Look::Outline => (theme.transparent, theme.foreground, theme.border),
            Look::Chip => (theme.muted, theme.foreground.opacity(0.85), theme.transparent),
        };
        let chip = self.look == Look::Chip;
        let outlined = self.look == Look::Outline;
        let mut tag = div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap_1()
            .h(rems(if self.small { 1.375 } else { 1.5 }))
            .px(rems(match (chip, self.small) {
                (true, _) => 0.5,
                (false, true) => 0.375,
                (false, false) => 0.625,
            }))
            .when(outlined, |d| d.border_1().border_color(edge))
            .bg(ground)
            .text_color(text)
            .text_size(CAPTION)
            .line_height(relative(1.45))
            .whitespace_nowrap()
            .overflow_hidden()
            .children(self.children);
        tag = if chip {
            tag.rounded(radius_md(cx))
        } else {
            tag.rounded_full().font_weight(FontWeight::MEDIUM)
        };
        tag.style().refine(&self.style);
        tag
    }
}

#[cfg(test)]
mod tests {
    use super::{Look, Tag};

    #[::core::prelude::v1::test]
    fn a_new_tag_is_on_the_quiet_ground() {
        for tag in [Tag::new(), Tag::default()] {
            assert!(tag.look == Look::Secondary && !tag.small);
        }
        assert!(Tag::primary().look == Look::Primary);
    }
}
