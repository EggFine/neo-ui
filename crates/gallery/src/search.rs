// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The gallery's one search: a box in the middle of the title bar that takes
//! the typing itself, with the pages it finds in a list right under it, as
//! wide as it. Up and Down move along the list, Enter opens the page, Escape
//! closes the list. The sidebar is left as it is, folded or not.
//!
//! In a title bar too narrow for the box, it folds to a magnifier, which
//! opens it; Ctrl+K (⌘K on a Mac) does too.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::input::{Enter, Escape, InputEvent, InputState, MoveDown, MoveUp};
use gpui_kit::base::{
    Align, ElementExt as _, POPUP_PRIORITY, Placement, Positioner, TestSupportExt as _,
    layer_priority,
};
use gpui_kit::component::{ActiveTheme as _, Icon, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, CONTROL_XS, FIELD_ICON, radius_lg, radius_md};
use neo_ui::{Button, Input, format_shortcut_chord, kbd, with_shortcut};

use crate::gallery::{Gallery, SEARCH_KEYS};
use crate::nav::{GROUPS, Page, group_title};
use crate::ui_text;

/// A window narrower than this leaves the title bar too little room for the
/// box, the bar giving its middle about a third of the window: the box folds
/// to a magnifier.
pub(crate) const SEARCH_FITS: Rems = Rems(44.);
/// The box is as tall as the title bar's own search box.
const BOX_HEIGHT: Rems = Rems(1.875);
/// How many pages the list shows before it scrolls.
const LIST_ROWS: f32 = 8.;
/// How far under the box the list opens.
const LIST_GAP: Pixels = px(4.);

/// What the search keeps between frames.
pub(crate) struct Search {
    pub(crate) field: Entity<InputState>,
    /// Whether the list of what it finds shows.
    pub(crate) open: bool,
    /// The page the keys are on, by its place in the list.
    pub(crate) pick: usize,
    /// In a title bar too narrow for the box, whether it is opened.
    pub(crate) unfolded: bool,
    /// Where the box was last drawn, for the list under it.
    anchor: Rc<Cell<Bounds<Pixels>>>,
    scroll: ScrollHandle,
}

impl Search {
    pub(crate) fn new(field: Entity<InputState>) -> Self {
        Self {
            field,
            open: false,
            pick: 0,
            unfolded: false,
            anchor: Rc::default(),
            scroll: ScrollHandle::new(),
        }
    }

    /// Whether the box has the focus.
    pub(crate) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.field.read(cx).focus_handle(cx).is_focused(window)
    }

    /// The pages what is typed finds, in the sidebar's order; none while
    /// nothing is typed.
    pub(crate) fn found(&self, cx: &App) -> Vec<Page> {
        let query = self.field.read(cx).value();
        if query.trim().is_empty() {
            return Vec::new();
        }
        Page::all().filter(|page| page.matches(&query)).collect()
    }
}

impl Gallery {
    /// What the box hears from its field: typing opens the list on the first
    /// page found, or closes it once the box is empty. Whether the field has
    /// the focus is read as the box is drawn, not heard: a window that is not
    /// the active one tells its fields of no focus coming or going.
    pub(crate) fn heard_search(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        let empty = self.search.field.read(cx).value().trim().is_empty();
        match event {
            InputEvent::Change => {
                self.search.open = !empty;
                self.search.pick = 0;
                self.search.scroll.scroll_to_item(0);
            }
            _ => return,
        }
        cx.notify();
    }

    /// Puts the focus in the box, opening it first when the title bar has
    /// folded it to a magnifier: what Ctrl+K (⌘K on a Mac) does. The sidebar
    /// stays as it is.
    pub(crate) fn focus_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.search.unfolded {
            self.search.unfolded = true;
            cx.notify();
        }
        self.search
            .field
            .update(cx, |field, cx| field.focus(window, cx));
    }

    /// Moves the keys along the list, opening it first if it is closed.
    fn step_search(&mut self, down: bool, cx: &mut Context<Self>) {
        let count = self.search.found(cx).len();
        if count == 0 {
            return;
        }
        if !self.search.open {
            self.search.open = true;
        } else if down {
            self.search.pick = (self.search.pick + 1).min(count - 1);
        } else {
            self.search.pick = self.search.pick.saturating_sub(1);
        }
        self.search.scroll.scroll_to_item(self.search.pick);
        cx.notify();
    }

    /// Opens `page` from the list: the box empties and gives the focus back,
    /// so that the keys go to the window again.
    fn open_found(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.open(page, cx);
        self.search.open = false;
        self.search.unfolded = false;
        self.search
            .field
            .update(cx, |field, cx| field.set_value("", window, cx));
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// Escape closes the list; with it closed, it empties the box; with the
    /// box empty, it leaves it, folding a box the magnifier opened.
    fn escape_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.search.open {
            self.search.open = false;
        } else if !self.search.field.read(cx).value().is_empty() {
            self.search
                .field
                .update(cx, |field, cx| field.set_value("", window, cx));
        } else {
            self.search.unfolded = false;
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    /// What the middle of the title bar holds: the box, or, in a bar too
    /// narrow for it, the magnifier that opens it.
    pub(crate) fn render_search(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let fits = window.viewport_size().width >= SEARCH_FITS.to_pixels(window.rem_size());
        // Opened from the magnifier, the box stays while it has the focus or
        // holds something typed.
        let unfolded = self.search.unfolded
            && (self.search.focused(window, cx) || !self.search.field.read(cx).value().is_empty());
        if !fits && !unfolded {
            let tip = with_shortcut(ui_text!("nav.search"), SEARCH_KEYS);
            return Button::new("gallery-search-open")
                .ghost()
                .small()
                .icon(Lucide::Search)
                .tooltip(tip)
                .on_click(cx.listener(|this, _, window, cx| this.focus_search(window, cx)))
                .into_any_element();
        }

        let theme = cx.theme();
        let (muted, page) = (theme.muted_foreground, theme.background);
        let query = self.search.field.read(cx).value();
        let anchor = self.search.anchor.clone();
        let field = Input::new(&self.search.field)
            .small()
            .cleanable(true)
            .accessibility_label(ui_text!("nav.search"))
            .prefix(Icon::new(Lucide::Search).size(FIELD_ICON).text_color(muted))
            // The keys that come here, while there is nothing to clear and
            // the room to say them.
            .when(query.is_empty() && fits, |field| {
                field.suffix(kbd(format_shortcut_chord(SEARCH_KEYS), cx))
            })
            .h(BOX_HEIGHT)
            .w_full()
            .rounded(radius_lg(cx))
            .bg(page.opacity(0.6));
        div()
            .id("gallery-search")
            .test_support()
            // The box takes the press: no window is moved from it.
            .occlude()
            .w_full()
            .min_w_0()
            .on_prepaint(move |bounds, _, _| anchor.set(bounds))
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| {
                cx.stop_propagation();
                this.step_search(true, cx);
            }))
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| {
                cx.stop_propagation();
                this.step_search(false, cx);
            }))
            .capture_action(cx.listener(|this, enter: &Enter, window, cx| {
                if enter.secondary || enter.shift {
                    return;
                }
                cx.stop_propagation();
                let found = this.search.found(cx);
                if this.search.open
                    && let Some(&page) = found.get(this.search.pick)
                {
                    this.open_found(page, window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                cx.stop_propagation();
                this.escape_search(window, cx);
            }))
            .child(field)
            .children(self.render_found(window, cx))
            .into_any_element()
    }

    /// The list of the pages found, right under the box and as wide as it,
    /// over the window; one line saying so when nothing is found.
    fn render_found(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Leaving the box, by a click anywhere else too, closes the list.
        if !self.search.open || !self.search.focused(window, cx) {
            return None;
        }
        let found = self.search.found(cx);
        let anchor = self.search.anchor.get();
        let theme = cx.theme();
        let (accent, on_accent, quiet) = (
            theme.accent,
            theme.accent_foreground,
            theme.muted_foreground,
        );
        let radius = radius_md(cx);
        let count = found.len();
        let pick = self.search.pick.min(count.saturating_sub(1));
        let rows = found.into_iter().enumerate().map(|(at, page)| {
            let lit = at == pick;
            let group = GROUPS
                .iter()
                .find(|group| group.pages.contains(&page))
                .map(group_title);
            div()
                .id(ElementId::Name(format!("gallery-found-{}", page.id()).into()))
                .test_support()
                .role(Role::ListBoxOption)
                .aria_label(page.title())
                .aria_selected(lit)
                .aria_position_in_set(at + 1)
                .aria_size_of_set(count)
                .when(lit, |this| this.aria_active_descendant())
                .h(CONTROL_XS)
                .flex_shrink_0()
                .px_2()
                .flex()
                .items_center()
                .gap_2()
                .rounded(radius)
                .text_size(BODY)
                .cursor_pointer()
                .when(lit, |this| this.bg(accent).text_color(on_accent))
                .child(
                    Icon::new(page.icon())
                        .size(FIELD_ICON)
                        .flex_shrink_0()
                        .when(!lit, |icon| icon.text_color(quiet)),
                )
                .child(div().flex_1().min_w_0().truncate().child(page.title()))
                .children(group.map(|group| {
                    div()
                        .flex_shrink_0()
                        .text_size(CAPTION)
                        .when(!lit, |this| this.text_color(quiet))
                        .child(group)
                }))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered && this.search.pick != at {
                        this.search.pick = at;
                        cx.notify();
                    }
                }))
                // On the press, before the box loses the focus to it.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        window.prevent_default();
                        cx.stop_propagation();
                        this.open_found(page, window, cx);
                    }),
                )
        });
        let body = if count == 0 {
            div()
                .id("gallery-found-none")
                .test_support()
                .px_2()
                .h(CONTROL_XS)
                .flex()
                .items_center()
                .text_size(BODY)
                .text_color(quiet)
                .child(ui_text!("nav.nothing"))
                .into_any_element()
        } else {
            div()
                .id("gallery-found-rows")
                .max_h(rems(CONTROL_XS.0 * LIST_ROWS))
                .overflow_y_scroll()
                .track_scroll(&self.search.scroll)
                .flex()
                .flex_col()
                .children(rows)
                .into_any_element()
        };
        let panel = div()
            .id("gallery-found")
            .test_support()
            .role(Role::ListBox)
            .aria_label(ui_text!("nav.found"))
            .popover_style(cx)
            .rounded(radius_lg(cx))
            .w(anchor.size.width.max(window.rem_size() * 12.))
            .p_1()
            .child(body);
        Some(
            deferred(
                Positioner::side(anchor)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .offset(LIST_GAP)
                    .margin(px(8.))
                    .occlude()
                    .child(panel),
            )
            .with_priority(layer_priority(POPUP_PRIORITY))
            .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{
        AnyWindowHandle, AppContext as _, Bounds, Entity, Focusable as _, TestAppContext,
        WindowBounds, WindowOptions, px, size,
    };
    use neo_look::{Look, Motion};

    use crate::gallery::{Gallery, bind_keys};
    use crate::nav::Page;

    async fn open(width: f32, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Gallery>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
            bind_keys(cx);
        });
        let (window, gallery) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(width), px(840.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| cx.new(|cx| Gallery::new(Page::Home, window, cx)),
                )
            })
            .await
            .expect("open the gallery");
        draw(window, cx);
        (window, gallery)
    }

    fn draw(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..3 {
            cx.update_window(window, |_, window, cx| {
                gpui_kit::base::test_support::begin_frame(window);
                window.render_frame(cx);
            })
            .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        let key = if key == "search" {
            if cx.update(|cx| cx.platform_info().is_mac()) {
                "cmd-k"
            } else {
                "ctrl-k"
            }
        } else {
            key
        };
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        draw(window, cx);
    }

    fn type_in(text: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.input(text, cx))
            .expect("window is open");
        draw(window, cx);
    }

    /// Whether the box has the focus.
    fn searching(
        window: AnyWindowHandle,
        gallery: &Entity<Gallery>,
        cx: &mut TestAppContext,
    ) -> bool {
        cx.update_window(window, |_, window, cx| {
            gallery
                .read(cx)
                .search
                .field
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        })
        .expect("window is open")
    }

    fn has(window: AnyWindowHandle, id: &'static str, cx: &mut TestAppContext) -> bool {
        cx.update_window(window, |_, window, _| window.try_find(id).is_some())
            .expect("window is open")
    }

    fn bounds(
        window: AnyWindowHandle,
        id: &str,
        cx: &mut TestAppContext,
    ) -> Bounds<gpui_kit::Pixels> {
        let id = gpui_kit::ElementId::Name(id.to_string().into());
        cx.update_window(window, |_, window, _| window.find(id).bounds())
            .expect("window is open")
    }

    /// The page the keys are on in the list, by its id.
    fn picked(window: AnyWindowHandle, found: &[Page], cx: &mut TestAppContext) -> Option<Page> {
        cx.update_window(window, |_, window, _| {
            found.iter().copied().find(|page| {
                let id = gpui_kit::ElementId::Name(format!("gallery-found-{}", page.id()).into());
                window.find(id).selected() == Some(true)
            })
        })
        .expect("window is open")
    }

    /// The platform's Ctrl+K (⌘K on a Mac) puts the focus in the title
    /// bar's search box, the gallery's one search, and leaves the sidebar as
    /// it is, open or folded to a rail.
    #[gpui_kit::test]
    #[allow(
        clippy::await_holding_lock,
        reason = "a test runs on one thread; the lock only keeps other tests' language apart"
    )]
    async fn ctrl_k_puts_the_focus_in_the_title_bars_search(cx: &mut TestAppContext) {
        // The pages it finds are found by their titles in this language.
        let _language = crate::sample_text::hold_language();
        let (window, gallery) = open(1280., cx).await;
        assert!(
            has(window, "gallery-search", cx),
            "the box is in the title bar"
        );
        assert!(!searching(window, &gallery, cx));
        press("search", window, cx);
        assert!(
            searching(window, &gallery, cx),
            "the keys put the focus in the box"
        );

        cx.update_window(window, |_, window, cx| {
            gallery.update(cx, |gallery, cx| {
                gallery.sidebar_folded = true;
                gallery.focus.focus(window, cx);
                cx.notify();
            })
        })
        .expect("window is open");
        draw(window, cx);
        assert!(!searching(window, &gallery, cx));
        press("search", window, cx);
        assert!(searching(window, &gallery, cx));
        assert!(
            gallery.read_with(cx, |gallery, _| gallery.sidebar_folded),
            "the sidebar stays folded: the search is in the title bar"
        );
    }

    /// Typing lists the pages found right under the box, as wide as it, the
    /// first one picked; Up and Down move along it, Enter opens the page and
    /// empties the box, all with the sidebar folded too, which no search
    /// filters.
    #[gpui_kit::test]
    #[allow(
        clippy::await_holding_lock,
        reason = "a test runs on one thread; the lock only keeps other tests' language apart"
    )]
    async fn typing_lists_the_pages_found_and_enter_opens_one(cx: &mut TestAppContext) {
        // The pages it finds are found by their titles in this language.
        let _language = crate::sample_text::hold_language();
        let (window, gallery) = open(1280., cx).await;
        gallery.update(cx, |gallery, cx| {
            gallery.sidebar_folded = true;
            cx.notify();
        });
        draw(window, cx);
        press("search", window, cx);
        assert!(!has(window, "gallery-found", cx), "nothing typed, no list");
        type_in("ta", window, cx);
        let found = gallery.read_with(cx, |gallery, cx| gallery.search.found(cx));
        assert!(
            found.len() > 2,
            "more than two pages hold \"ta\": {found:?}"
        );

        let (field, list) = (
            bounds(window, "gallery-search", cx),
            bounds(window, "gallery-found", cx),
        );
        assert!(list.top() >= field.bottom(), "the list opens under the box");
        assert!(list.top() - field.bottom() < px(8.), "right under it");
        assert!(
            (list.left() - field.left()).abs() < px(0.5),
            "lined up on its left"
        );
        assert!(
            (list.size.width - field.size.width).abs() < px(0.5),
            "as wide as the box"
        );
        assert_eq!(picked(window, &found, cx), Some(found[0]));

        press("down", window, cx);
        press("down", window, cx);
        assert_eq!(picked(window, &found, cx), Some(found[2]));
        press("up", window, cx);
        assert_eq!(picked(window, &found, cx), Some(found[1]));
        assert!(searching(window, &gallery, cx), "the keys stay in the box");

        press("enter", window, cx);
        gallery.read_with(cx, |gallery, cx| {
            assert_eq!(gallery.page, found[1], "Enter opens the page picked");
            assert!(
                gallery.search.field.read(cx).value().is_empty(),
                "the box empties"
            );
            assert!(gallery.sidebar_folded, "the sidebar is as it was");
        });
        assert!(!has(window, "gallery-found", cx), "the list closes");
        assert!(
            !searching(window, &gallery, cx),
            "the keys go back to the window"
        );
    }

    /// With nothing found the list says so in one line; Escape closes it,
    /// then empties the box, then leaves it.
    #[gpui_kit::test]
    #[allow(
        clippy::await_holding_lock,
        reason = "a test runs on one thread; the lock only keeps other tests' language apart"
    )]
    async fn escape_closes_the_list_and_nothing_found_says_so(cx: &mut TestAppContext) {
        // The pages it finds are found by their titles in this language.
        let _language = crate::sample_text::hold_language();
        let (window, gallery) = open(1280., cx).await;
        press("search", window, cx);
        type_in("zzq", window, cx);
        assert!(gallery.read_with(cx, |gallery, cx| gallery.search.found(cx).is_empty()));
        assert!(has(window, "gallery-found", cx), "the list opens to say so");
        assert!(has(window, "gallery-found-none", cx), "in one line");

        press("escape", window, cx);
        assert!(!has(window, "gallery-found", cx), "Escape closes the list");
        assert_eq!(
            gallery.read_with(cx, |gallery, cx| gallery.search.field.read(cx).value()),
            "zzq",
            "and keeps what was typed"
        );
        press("escape", window, cx);
        assert!(gallery.read_with(cx, |gallery, cx| {
            gallery.search.field.read(cx).value().is_empty()
        }));
        assert!(searching(window, &gallery, cx));
        press("escape", window, cx);
        assert!(!searching(window, &gallery, cx), "an empty box lets go");
    }

    /// A press in the box, and a drag across what is typed, select text:
    /// they do not move the window, as the rest of the title bar does.
    #[gpui_kit::test]
    #[allow(
        clippy::await_holding_lock,
        reason = "a test runs on one thread; the lock only keeps other tests' language apart"
    )]
    async fn a_drag_in_the_box_does_not_move_the_window(cx: &mut TestAppContext) {
        // The pages it finds are found by their titles in this language.
        let _language = crate::sample_text::hold_language();
        use gpui_kit::{Modifiers, MouseButton, VisualTestContext, point};

        let (window, gallery) = open(1280., cx).await;
        press("search", window, cx);
        type_in("button", window, cx);
        let field = bounds(window, "gallery-search", cx);
        let at = point(field.left() + px(48.), field.center().y);
        let mut visual = VisualTestContext::from_window(window, cx);
        visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        visual.simulate_mouse_move(
            point(at.x + px(20.), at.y),
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        visual.simulate_mouse_up(
            point(at.x + px(20.), at.y),
            MouseButton::Left,
            Modifiers::default(),
        );
        // The test platform's `start_window_move` is `unimplemented!()`: had
        // the drag reached it, this would not be reached.
        draw(window, cx);
        assert!(searching(window, &gallery, cx), "the box keeps the focus");
    }

    /// A title bar too narrow for the box shows a magnifier in its place,
    /// which opens it, as Ctrl+K does; left empty, it folds again.
    #[gpui_kit::test]
    #[allow(
        clippy::await_holding_lock,
        reason = "a test runs on one thread; the lock only keeps other tests' language apart"
    )]
    async fn a_title_bar_too_narrow_for_the_box_folds_it_to_a_magnifier(cx: &mut TestAppContext) {
        // The pages it finds are found by their titles in this language.
        let _language = crate::sample_text::hold_language();
        let (window, gallery) = open(640., cx).await;
        assert!(!has(window, "gallery-search", cx));
        assert!(
            has(window, "gallery-search-open", cx),
            "a magnifier instead"
        );

        cx.update_window(window, |_, window, cx| {
            window.click("gallery-search-open", cx)
        })
        .expect("window is open");
        draw(window, cx);
        assert!(
            has(window, "gallery-search", cx),
            "the magnifier opens the box"
        );
        assert!(searching(window, &gallery, cx), "with the focus in it");
        type_in("ta", window, cx);
        assert!(has(window, "gallery-found", cx));

        // The focus going elsewhere, as on a click on the page, closes the
        // list and leaves the box, which holds what was typed.
        cx.update_window(window, |_, window, cx| {
            gallery.update(cx, |gallery, cx| gallery.focus.focus(window, cx))
        })
        .expect("window is open");
        draw(window, cx);
        assert!(
            !has(window, "gallery-found", cx),
            "leaving the box closes the list"
        );
        assert!(
            has(window, "gallery-search", cx),
            "the box keeps what was typed"
        );

        press("search", window, cx);
        press("escape", window, cx);
        press("escape", window, cx);
        press("escape", window, cx);
        assert!(!searching(window, &gallery, cx));
        assert!(
            has(window, "gallery-search-open", cx),
            "left empty, it folds again"
        );

        press("search", window, cx);
        assert!(has(window, "gallery-search", cx), "Ctrl+K opens it too");
        assert!(searching(window, &gallery, cx));
    }
}
