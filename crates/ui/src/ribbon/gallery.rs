// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A ribbon gallery, as Word's styles are: a row of choices, the current one
//! marked, and a button at its end that opens all of them when they do not
//! fit in the row.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, RIBBON_ARROW, RIBBON_BODY, RIBBON_TILE};

use crate::{Button, ui_text};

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
}

impl RibbonGalleryItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            preview: None,
        }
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

    /// How many choices the row shows; the rest are under "more".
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

/// One choice as a tile: its preview over its label, marked when current.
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
    Button::new(ElementId::Name(format!("{scope}-{id}").into()))
        .ghost()
        .xsmall()
        .accessibility_label(item.label.clone())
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
                .w_full()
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
        let row: Vec<Button> = self
            .items
            .iter()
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
                .content(move |_, window, cx| {
                    let popover = cx.entity().downgrade();
                    let close: Then = Rc::new(move |window, cx| {
                        let _ = popover.update(cx, |state, cx| state.dismiss(window, cx));
                    });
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
