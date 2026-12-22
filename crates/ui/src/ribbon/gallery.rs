// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A ribbon gallery, as Word's styles are: a row of choices, the current one
//! marked, and a button at its end that opens all of them when they do not
//! fit in the row.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, RIBBON_ARROW, RIBBON_BODY, RIBBON_ICON, RIBBON_TILE};

use super::button::{ICON_GAP, LABEL_LINE};
use crate::{Button, Popover, ui_text};

type Preview = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type SelectHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;
type Then = Rc<dyn Fn(&mut Window, &mut App)>;

/// How many choices a gallery's row shows unless told otherwise.
const DEFAULT_VISIBLE: usize = 4;

/// One choice of a [`RibbonGallery`].
#[derive(Clone)]
pub struct RibbonGalleryItem {
    id: SharedString,
    label: SharedString,
    preview: Option<Preview>,
    icon: Option<Icon>,
    tooltip: Option<SharedString>,
}

impl RibbonGalleryItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            preview: None,
            icon: None,
            tooltip: None,
        }
    }

    /// An icon drawn over the label, both centered, at the size of a large
    /// ribbon button's icon, as a slide transition's choices are; the two
    /// are centered as one top to bottom in the tile. A screen reader still
    /// says the label. When the item also has a
    /// [`preview`](Self::preview), the preview is drawn and the icon is not.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// What the tile's tooltip says while the pointer rests anywhere on it,
    /// over its preview or icon and over its name alike, where a longer
    /// text than the name helps, such as what a theme's fonts are. Without
    /// it the tooltip says the label. A screen reader still says the label.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// What the choice looks like, drawn above its label, such as a style's
    /// sample text in that style. It is drawn in the row and again among all
    /// the choices, so it is a builder.
    pub fn preview(
        mut self,
        preview: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.preview = Some(Rc::new(preview));
        self
    }
}

/// A row of choices with the current one marked, and "more" to see them all.
#[derive(IntoElement)]
pub struct RibbonGallery {
    id: SharedString,
    label: SharedString,
    items: Vec<RibbonGalleryItem>,
    selected: Option<SharedString>,
    visible: usize,
    on_select: Option<SelectHandler>,
}

impl RibbonGallery {
    /// `label` names the gallery for assistive technology, such as "Styles".
    /// The choices' ids are `{id}-{choice}` in the row, `{id}-all-{choice}`
    /// among all of them, and "more" is `{id}-more`.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
            selected: None,
            visible: DEFAULT_VISIBLE,
            on_select: None,
        }
    }

    pub fn item(mut self, item: RibbonGalleryItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = RibbonGalleryItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The choice that is current, by its id.
    pub fn selected(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected = id.map(Into::into);
        self
    }

    /// How many choices the row shows; the rest are under "more". The row
    /// shows the run of `count` choices that holds the current one, as
    /// Word's gallery does, so that what is current is always in sight: the
    /// first `count` while the current one is among them, or none is, and
    /// the last `count` when the current one is in a last, shorter run, so
    /// that the row stays full and as wide as before.
    pub fn visible(mut self, count: usize) -> Self {
        self.visible = count.max(1);
        self
    }

    /// Called with the id of the choice picked.
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

/// Where the row starts among `len` choices that show `visible` at a time:
/// at the run of `visible` that holds the current choice, at `selected`. A
/// last run shorter than the others starts earlier, at the last `visible`
/// choices, so that the row stays full: as wide whatever is current, it
/// moves nothing beside it when a choice is picked.
fn row_start(len: usize, visible: usize, selected: Option<usize>) -> usize {
    let Some(at) = selected else {
        return 0;
    };
    let run = at / visible * visible;
    run.min(len.saturating_sub(visible))
}

/// One choice as a tile: its preview or its icon over its label, marked
/// when current.
fn tile(
    scope: &str,
    item: &RibbonGalleryItem,
    selected: bool,
    after: Option<Then>,
    on_select: Option<SelectHandler>,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let primary = cx.theme().primary;
    let id = item.id.clone();
    let preview = item.preview.as_ref().map(|preview| preview(window, cx));
    let has_preview = preview.is_some();
    // A preview wins over an icon: it is the fuller picture of the choice.
    let icon = item.icon.clone().filter(|_| !has_preview);
    let has_icon = icon.is_some();
    let selector = format!("{scope}-{id}");
    Button::new(ElementId::Name(selector.clone().into()))
        .ghost()
        .xsmall()
        .accessibility_label(item.label.clone())
        // On the whole tile, so that its name shows it as well as its
        // picture: the name, which a narrow tile may cut short, or more.
        .tooltip(item.tooltip.clone().unwrap_or_else(|| item.label.clone()))
        .selected(selected)
        .aria_selected(selected)
        .when(selected, |tile| tile.border_color(primary))
        .w(RIBBON_TILE)
        .h(RIBBON_BODY)
        .px_1()
        .flex_col()
        .justify_center()
        .gap_0p5()
        // A preview starts at the tile's leading edge, as Word's do, so that
        // one too wide for it is cut at its end rather than at both.
        .when(preview.is_some(), |tile| tile.items_start())
        // An icon and its label, as one, are centered in the tile both ways,
        // so that the room over the icon is the room under the name, also
        // inside the mark of the current choice; with the gap and the line
        // of a large button's, they stand where its icon and name stand.
        .when(has_icon, |tile| tile.items_center().gap(ICON_GAP))
        .children(icon.map(|icon| {
            let selector = selector.clone();
            div()
                .when(cfg!(test), |this| {
                    this.debug_selector(move || format!("{selector}-icon"))
                })
                .flex()
                .flex_shrink_0()
                .child(icon.size(RIBBON_ICON))
        }))
        .children(preview.map(|preview| {
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .items_center()
                .justify_start()
                .overflow_hidden()
                .child(preview)
        }))
        .child(
            div()
                .when(cfg!(test), |this| {
                    this.debug_selector(move || format!("{selector}-label"))
                })
                // Under an icon the label is as wide as its words, centered by
                // the tile, and cut at the tile's edges when longer.
                .when(has_icon, |label| {
                    label.max_w_full().flex_none().h(LABEL_LINE).line_height(LABEL_LINE)
                })
                .when(!has_icon, |label| label.w_full())
                .min_w_0()
                .text_size(CAPTION)
                .when(has_preview, |label| label.text_left())
                .when(!has_preview, |label| label.text_center())
                .truncate()
                .child(item.label.clone()),
        )
        .on_click(move |_, window, cx| {
            if let Some(on_select) = &on_select {
                on_select(&id, window, cx);
            }
            if let Some(after) = &after {
                after(window, cx);
            }
        })
}

impl RenderOnce for RibbonGallery {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let row_scope = self.id.to_string();
        let all_scope = format!("{}-all", self.id);
        let more_needed = self.items.len() > self.visible;
        let current = self
            .selected
            .as_ref()
            .and_then(|selected| self.items.iter().position(|item| &item.id == selected));
        let start = row_start(self.items.len(), self.visible, current);
        let row: Vec<Button> = self
            .items
            .iter()
            .skip(start)
            .take(self.visible)
            .map(|item| {
                let selected = self.selected.as_ref() == Some(&item.id);
                tile(
                    &row_scope,
                    item,
                    selected,
                    None,
                    self.on_select.clone(),
                    window,
                    cx,
                )
            })
            .collect();

        let more = more_needed.then(|| {
            let items = self.items.clone();
            let selected = self.selected.clone();
            let on_select = self.on_select.clone();
            let more_label = ui_text!("ribbon.more");
            Popover::new(ElementId::Name(format!("{}-more-popover", self.id).into()))
                .p_1()
                .trigger(
                    Button::new(ElementId::Name(format!("{}-more", self.id).into()))
                        .ghost()
                        .xsmall()
                        .icon(Icon::new(IconName::ChevronDown).size(rems(0.75)))
                        .accessibility_label(more_label.clone())
                        .tooltip(more_label)
                        .w(RIBBON_ARROW)
                        .px_0()
                        .h(RIBBON_BODY),
                )
                .content(move |panel, window, cx| {
                    let panel = panel.clone();
                    let close: Then = Rc::new(move |window, cx| panel.dismiss(window, cx));
                    let tiles: Vec<Button> = items
                        .iter()
                        .map(|item| {
                            tile(
                                &all_scope,
                                item,
                                selected.as_ref() == Some(&item.id),
                                Some(close.clone()),
                                on_select.clone(),
                                window,
                                cx,
                            )
                        })
                        .collect();
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_0p5()
                        .max_w(RIBBON_TILE * 5.)
                        .children(tiles)
                })
        });

        div()
            .id(ElementId::Name(self.id.clone()))
            .role(Role::List)
            .aria_label(self.label)
            .test_support()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap_0p5()
            .h(RIBBON_BODY)
            .children(row)
            .children(more)
    }
}
