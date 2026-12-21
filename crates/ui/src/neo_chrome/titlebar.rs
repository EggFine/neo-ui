// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared frameless desktop titlebar matching NCL's
//! `crates/app/src/shell/chrome/titlebar.rs` pixel-for-pixel:
//! - Exact height (`2.625rem` = `TITLE_BAR`)
//! - Left cluster: `[Icon] [AppName] [ChannelPill] [Fold] [<] [>]`
//! - Centered responsive `Ctrl+K` command-palette search pill with `120ms`
//!   smooth border/surface/icon hover transitions
//! - Right cluster: `extra_right` slots, dark/light circular-reveal toggle
//!   (passing click `Option<Point<Pixels>>`), and native OS window controls.
//!
//! A window with no sidebar or pages to go back through, such as a document
//! editor's, leaves out the fold and history buttons
//! ([`NeoTitlebarProps::navigation`]), shows what it is about in the middle
//! instead of the search pill ([`NeoTitlebarProps::center`]), and may leave
//! out the light/dark button ([`NeoTitlebarProps::mode_toggle`]). Such a
//! window may put its quick commands after its name
//! ([`NeoTitlebarProps::push_left`]), as Word puts save, undo and redo; the
//! name in the middle then gives up room before they do.

use std::rc::Rc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::{InteractiveElementExt as _, TestSupportExt as _};
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, ThemeStyled as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    TITLE_BAR, TypeScale as _, chrome_hover, mix, radius_lg, radius_sm,
};

use super::{NeoChromeCallback, hover_progress, keeps_the_press, track_hover};
use crate::{Button, keyboard_focus, ring_inside};

fn to_shared(s: std::borrow::Cow<'_, str>) -> SharedString {
    SharedString::from(s.into_owned())
}

/// Exact NCL titlebar height (`2.625rem`).
pub const NEO_TITLEBAR_HEIGHT: Rems = TITLE_BAR;
/// Width of each native caption button (`3.0rem`).
pub const NEO_TITLEBAR_CAPTION_WIDTH: Rems = Rems(3.0);
/// Combined width of the three native caption buttons (`9.0rem`), used as the
/// left `flex_basis` so the centered search pill stays optically balanced.
pub const NEO_TITLEBAR_CAPTIONS_WIDTH: Rems = Rems(9.0);

/// Navigation history availability reflected in the titlebar's `<` and `>`
/// buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NeoTitlebarHistory {
    pub can_back: bool,
    pub can_forward: bool,
}

impl NeoTitlebarHistory {
    pub const fn new(can_back: bool, can_forward: bool) -> Self {
        Self {
            can_back,
            can_forward,
        }
    }

    /// Computes history availability safely from a zero-based cursor `index`
    /// and total `len` with zero underflow/overflow risk.
    pub const fn from_cursor(index: usize, len: usize) -> Self {
        if len == 0 {
            return Self {
                can_back: false,
                can_forward: false,
            };
        }
        let clamped = if index >= len { len - 1 } else { index };
        Self {
            can_back: clamped > 0,
            can_forward: clamped + 1 < len,
        }
    }

    /// Returns `true` if either backward or forward navigation is available.
    pub const fn any_available(&self) -> bool {
        self.can_back || self.can_forward
    }
}

/// Visual state and slots rendered by [`render_neo_titlebar`].
pub struct NeoTitlebarProps {
    pub app_name: SharedString,
    pub channel_badge: Option<SharedString>,
    pub channel_element: Option<AnyElement>,
    pub icon: AnyElement,
    pub search_placeholder: SharedString,
    pub shortcut_hint: SharedString,
    pub sidebar_folded: bool,
    pub controls_disabled: bool,
    pub history: NeoTitlebarHistory,
    pub is_dark: bool,
    /// Quick commands after the app's name, such as save, undo and redo.
    pub extra_left: Vec<AnyElement>,
    pub extra_right: Vec<AnyElement>,
    /// Whether the sidebar fold and the back and forward buttons show.
    pub navigation: bool,
    /// What stands in the middle in place of the search pill.
    pub center: Option<AnyElement>,
    /// Whether the light/dark button shows.
    pub mode_toggle: bool,
}

impl NeoTitlebarProps {
    pub fn new(app_name: impl Into<SharedString>, icon: impl IntoElement) -> Self {
        Self {
            app_name: app_name.into(),
            channel_badge: None,
            channel_element: None,
            icon: icon.into_any_element(),
            search_placeholder: to_shared(rust_i18n::t!("neo_chrome.titlebar.search_placeholder")),
            shortcut_hint: SharedString::new_static("Ctrl+K"),
            sidebar_folded: false,
            controls_disabled: false,
            history: NeoTitlebarHistory::default(),
            is_dark: false,
            extra_left: Vec::new(),
            extra_right: Vec::new(),
            navigation: true,
            center: None,
            mode_toggle: true,
        }
    }

    pub fn channel_badge(mut self, badge: Option<SharedString>) -> Self {
        self.channel_badge = badge;
        self
    }

    pub fn channel_element(mut self, el: AnyElement) -> Self {
        self.channel_element = Some(el);
        self
    }

    pub fn search_placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.search_placeholder = placeholder.into();
        self
    }

    pub fn shortcut_hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.shortcut_hint = hint.into();
        self
    }

    pub fn sidebar_folded(mut self, folded: bool) -> Self {
        self.sidebar_folded = folded;
        self
    }

    /// Disables sidebar fold, navigation history, and command-palette search
    /// controls (e.g. while a modal side drawer is open).
    pub fn controls_disabled(mut self, disabled: bool) -> Self {
        self.controls_disabled = disabled;
        self
    }

    pub fn history(mut self, history: NeoTitlebarHistory) -> Self {
        self.history = history;
        self
    }

    pub fn is_dark(mut self, is_dark: bool) -> Self {
        self.is_dark = is_dark;
        self
    }

    /// Puts `element` after the app's name (and its channel), before the
    /// sidebar and history buttons: a quick command such as save or undo.
    pub fn push_left(mut self, element: impl IntoElement) -> Self {
        self.extra_left.push(element.into_any_element());
        self
    }

    pub fn extra_right(mut self, elements: Vec<AnyElement>) -> Self {
        self.extra_right = elements;
        self
    }

    pub fn push_right(mut self, element: impl IntoElement) -> Self {
        self.extra_right.push(element.into_any_element());
        self
    }

    /// Shows or leaves out the sidebar fold and the back and forward buttons:
    /// out for a window with neither a sidebar nor pages to go back through.
    pub fn navigation(mut self, shown: bool) -> Self {
        self.navigation = shown;
        self
    }

    /// Puts `center` in the middle in place of the search pill, such as the
    /// name of the document the window shows. It gets the pill's width, so
    /// the bar keeps its balance: truncate what may be longer. It is part of
    /// the drag area unless it takes the press itself.
    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_any_element());
        self
    }

    /// Shows or leaves out the light/dark button: out for an app whose look
    /// follows the system, or is chosen elsewhere.
    pub fn mode_toggle(mut self, shown: bool) -> Self {
        self.mode_toggle = shown;
        self
    }
}

/// Theme-mode toggle callback receiving optional pointer click coordinates so
/// callers can trigger a circular theme-reveal transition from the button.
pub type NeoToggleDarkCallback = Rc<dyn Fn(Option<Point<Pixels>>, &mut Window, &mut App)>;

/// Interactive callbacks wired into [`render_neo_titlebar`].
///
/// Leaving `on_minimize`, `on_maximize`, or `on_close` as `None` leaves the
/// button to the system. On Windows that is native `WindowControlArea::{Min,
/// Max, Close}` hit testing (which keeps Windows 11 Snap Layouts); on Linux
/// the button minimizes, zooms or removes the window itself, and a window
/// removed that way asks no `on_window_should_close` first. Providing
/// `Some(cb)` invokes `cb` explicitly on click (e.g. for custom quit
/// confirmation or tray rules).
#[derive(Default)]
pub struct NeoTitlebarCallbacks {
    pub on_toggle_sidebar: Option<NeoChromeCallback>,
    pub on_back: Option<NeoChromeCallback>,
    pub on_forward: Option<NeoChromeCallback>,
    pub on_open_search: Option<NeoChromeCallback>,
    pub on_toggle_dark: Option<NeoToggleDarkCallback>,
    pub on_minimize: Option<NeoChromeCallback>,
    pub on_maximize: Option<NeoChromeCallback>,
    pub on_close: Option<NeoChromeCallback>,
}

impl NeoTitlebarCallbacks {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_toggle_sidebar(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle_sidebar = Some(Rc::new(f));
        self
    }

    pub fn on_back(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(f));
        self
    }

    pub fn on_forward(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_forward = Some(Rc::new(f));
        self
    }

    pub fn on_open_search(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open_search = Some(Rc::new(f));
        self
    }

    pub fn on_toggle_dark(
        mut self,
        f: impl Fn(Option<Point<Pixels>>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle_dark = Some(Rc::new(f));
        self
    }

    pub fn on_minimize(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_minimize = Some(Rc::new(f));
        self
    }

    pub fn on_maximize(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_maximize = Some(Rc::new(f));
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
}

/// One of the window's buttons. With no `on_click` and `system_hit_test`
/// (Windows), the system answers the pointer from its own hit test of the
/// window, and the button answers only `Enter` and `Space`.
#[allow(clippy::too_many_arguments)]
fn render_caption_button(
    id: &'static str,
    icon: Lucide,
    area: WindowControlArea,
    closes: bool,
    on_click: Option<NeoChromeCallback>,
    system_hit_test: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let elem_id = ElementId::Name(id.into());
    // A stop for `Tab` like any button, at the end of the bar. A press of
    // the pointer leaves the focus where it was, as the system's own
    // window buttons do: it stays in what the window was being used for.
    let focus = keyboard_focus(&elem_id, window, cx).0.tab_stop(true);
    let said = match area {
        WindowControlArea::Min => rust_i18n::t!("neo_chrome.titlebar.minimize"),
        WindowControlArea::Max if window.is_maximized() => {
            rust_i18n::t!("neo_chrome.titlebar.restore")
        }
        WindowControlArea::Max => rust_i18n::t!("neo_chrome.titlebar.maximize"),
        _ => rust_i18n::t!("neo_chrome.titlebar.close"),
    };
    let (hover_t, hovered) = hover_progress(&elem_id, window, cx);
    let theme = cx.theme();
    let rest_fg = theme.muted_foreground;
    let (over_bg, over_fg) = if closes {
        (theme.danger, theme.danger_foreground)
    } else {
        (chrome_hover(cx), theme.foreground)
    };
    let fg = mix(over_fg, hover_t, rest_fg);

    let btn = div()
        .id(elem_id)
        .role(Role::Button)
        .aria_label(to_shared(said))
        .test_support()
        .track_focus(&focus)
        // Inside its edge: the button meets the window's.
        .focus_visible(ring_inside(theme.ring))
        .h_full()
        .w(NEO_TITLEBAR_CAPTION_WIDTH)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_color(fg)
        .when(hover_t > 0.001, |d| d.bg(over_bg.opacity(hover_t)))
        .child(Icon::new(icon).size_3());

    let act = move |window: &mut Window| match area {
        WindowControlArea::Min => window.minimize_window(),
        WindowControlArea::Max => window.zoom_window(),
        _ => window.remove_window(),
    };
    let interactive = match on_click {
        Some(cb) => keeps_the_press(btn)
            .cursor_pointer()
            .on_click(move |_, window, cx| cb(window, cx)),
        // Windows answers the pointer from its own hit test of the window;
        // the keyboard is the button's to answer. The press is let through
        // to the system, and only kept from moving the focus.
        None if system_hit_test => btn
            .window_control_area(area)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(move |click, window, _| {
                if click.is_keyboard() {
                    act(window);
                }
            }),
        // Elsewhere nothing asks the window what lies under the pointer, so
        // the button does its work itself (macOS draws its own buttons and
        // never gets here).
        None => keeps_the_press(btn)
            .cursor_pointer()
            .on_click(move |_, window, _| act(window)),
    };

    track_hover(interactive, hovered).into_any_element()
}

/// Renders NCL's frameless window titlebar (`2.625rem` tall, clean drag
/// region, channel pill, sidebar fold & history controls, centered `Ctrl+K`
/// command pill, dark/light circular-reveal toggle, and OS caption buttons).
pub fn render_neo_titlebar(
    props: NeoTitlebarProps,
    callbacks: NeoTitlebarCallbacks,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let viewport = window.viewport_size();
    let rem = window.rem_size();
    let search_width = (viewport.width * 0.36).clamp(rem * 9., rem * 26.);
    let show_app_name = viewport.width > rem * 55.;

    let theme = cx.theme();
    let (fg, muted, primary, sidebar_fg) = (
        theme.foreground,
        theme.muted_foreground,
        theme.primary,
        theme.sidebar_foreground,
    );

    let channel_pill = if let Some(el) = props.channel_element {
        Some(
            keeps_the_press(
                div()
                    .id("neo-titlebar-channel-slot")
                    .mr(rems(0.375))
                    .flex_shrink_0(),
            )
            .child(el),
        )
    } else {
        props.channel_badge.and_then(|badge| {
            if badge.trim().is_empty() {
                return None;
            }
            let pill_id = ElementId::Name("neo-titlebar-channel-pill".into());
            let (hover_t, hovered) = hover_progress(&pill_id, window, cx);
            let alpha = 0.15 + 0.10 * hover_t;
            Some(
                keeps_the_press(
                    div()
                        .id("neo-titlebar-channel-slot")
                        .mr(rems(0.375))
                        .flex_shrink_0(),
                )
                .child(track_hover(
                    h_flex()
                        .id(pill_id)
                        .h(rems(1.25))
                        .px_2()
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(primary.opacity(alpha))
                        .text_caption()
                        .line_height(relative(1.45))
                        .font_medium()
                        .text_color(primary)
                        .whitespace_nowrap()
                        .child(badge),
                    hovered,
                )),
            )
        })
    };

    let on_toggle_sidebar = callbacks.on_toggle_sidebar;
    let on_back = callbacks.on_back;
    let on_forward = callbacks.on_forward;

    let controls_disabled = props.controls_disabled;
    let (navigation, mode_toggle) = (props.navigation, props.mode_toggle);
    let fold_btn = Button::new("neo-titlebar-fold-sidebar")
        .ghost()
        .disabled(controls_disabled)
        .icon(if props.sidebar_folded {
            Lucide::PanelLeftOpen
        } else {
            Lucide::PanelLeftClose
        })
        .tooltip(if props.sidebar_folded {
            to_shared(rust_i18n::t!("neo_chrome.titlebar.unfold_sidebar"))
        } else {
            to_shared(rust_i18n::t!("neo_chrome.titlebar.fold_sidebar"))
        })
        .when_some(on_toggle_sidebar, |btn, cb| {
            btn.on_click(move |_, window, cx| cb(window, cx))
        });

    let back_btn = Button::new("neo-titlebar-go-back")
        .ghost()
        .icon(Icon::new(Lucide::ChevronLeft).text_color(muted))
        .tooltip(to_shared(rust_i18n::t!("neo_chrome.titlebar.back")))
        .disabled(controls_disabled || !props.history.can_back)
        .when_some(on_back, |btn, cb| {
            btn.on_click(move |_, window, cx| cb(window, cx))
        });

    let forward_btn = Button::new("neo-titlebar-go-forward")
        .ghost()
        .icon(Icon::new(Lucide::ChevronRight).text_color(muted))
        .tooltip(to_shared(rust_i18n::t!("neo_chrome.titlebar.forward")))
        .disabled(controls_disabled || !props.history.can_forward)
        .when_some(on_forward, |btn, cb| {
            btn.on_click(move |_, window, cx| cb(window, cx))
        });

    let is_mac = cx.platform_info().is_mac();
    // A document window's name in the middle shrinks, and truncates, before
    // the commands at either side are cut off.
    let document = props.center.is_some();
    let quick = (!props.extra_left.is_empty()).then(|| {
        keeps_the_press(h_flex())
            .flex_shrink_0()
            .items_center()
            .gap(rems(0.125))
            .children(props.extra_left)
    });

    let left = h_flex()
        .flex_1()
        .flex_basis(if is_mac { rems(4.5) } else { NEO_TITLEBAR_CAPTIONS_WIDTH })
        .h_full()
        .when(!document, |row| row.min_w_0())
        .items_center()
        .gap_1()
        .map(|row| {
            if is_mac {
                row.pl(px(78.0))
            } else {
                row.pl(rems(0.9375))
            }
        })
        .child(
            div()
                .size(rems(1.625))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(props.icon),
        )
        .when(show_app_name, |row| {
            row.child(
                div()
                    .mx_1()
                    .flex_shrink_0()
                    .text_sm()
                    .font_semibold()
                    .text_color(fg)
                    .child(props.app_name),
            )
        })
        .children(channel_pill)
        .children(quick)
        .when(navigation, |row| {
            row.child(
                keeps_the_press(h_flex())
                    .gap_1()
                    .child(fold_btn)
                    .child(back_btn)
                    .child(forward_btn),
            )
        });

    // Center search pill with NCL's exact 120ms hover transitions.
    let search_id = ElementId::Name("neo-titlebar-search".into());
    let (search_hover_t, search_hovered) = hover_progress(&search_id, window, cx);
    let theme = cx.theme();
    let (page, strong, side_border, kbd_bg) = (
        theme.background,
        theme.foreground,
        theme.sidebar_border,
        theme.muted,
    );
    let search_border = mix(mix(strong, 0.18, page), search_hover_t, side_border);
    let search_fg = mix(strong, search_hover_t, muted);
    let search_icon_fg = mix(primary, search_hover_t, muted);
    let on_open_search = callbacks.on_open_search;
    let effective_shortcut: SharedString = if is_mac && props.shortcut_hint.as_ref() == "Ctrl+K" {
        SharedString::new_static("⌘K")
    } else {
        props.shortcut_hint
    };
    let show_shortcut = search_width >= rem * 12. && !effective_shortcut.trim().is_empty();

    let search_said = props.search_placeholder.clone();
    let opens_search = !controls_disabled && on_open_search.is_some();
    let (search_focus, search_ringed) = keyboard_focus(&search_id, window, cx);
    let search_focus = search_focus.tab_stop(opens_search);
    let search = track_hover(
        keeps_the_press(h_flex().id(search_id))
            // It opens the search, so it is a button, named by what it shows.
            .role(Role::Button)
            .aria_label(search_said)
            .when(show_shortcut, |el| el.aria_keyshortcuts(effective_shortcut.clone()))
            .aria_disabled(controls_disabled)
            .test_support()
            .track_focus(&search_focus)
            .when(search_ringed && opens_search, |el| el.focus_ring_style(window, cx))
            .h(rems(1.875))
            .w(search_width)
            .flex_shrink_0()
            .gap_2()
            .px_3()
            .rounded(radius_lg(cx))
            .border_1()
            .border_color(search_border)
            .bg(page.opacity(0.6 + 0.3 * search_hover_t))
            .when(controls_disabled, |el| el.opacity(0.5).cursor_default())
            .when(!controls_disabled, |el| {
                el.active(move |s| s.bg(page))
                    .cursor_pointer()
                    .when_some(on_open_search, |el, cb| {
                        el.on_click(move |_, window, cx| cb(window, cx))
                    })
            })
            .text_sm()
            .text_color(search_fg)
            .child(Icon::new(Lucide::Search).size_4().text_color(search_icon_fg))
            .child(div().flex_1().min_w_0().truncate().child(props.search_placeholder))
            .when(show_shortcut, |row| {
                row.child(
                    h_flex()
                        .h(rems(1.25))
                        .px(rems(0.375))
                        .flex_shrink_0()
                        .items_center()
                        .rounded(radius_sm(cx))
                        .bg(kbd_bg)
                        .text_caption()
                        .font_medium()
                        .text_color(muted)
                        .child(effective_shortcut),
                )
            }),
        search_hovered,
    );

    let middle = match props.center {
        Some(center) => h_flex()
            .w(search_width)
            .flex_shrink(1.)
            .min_w_0()
            .justify_center()
            .child(center)
            .into_any_element(),
        None => search.into_any_element(),
    };

    let on_toggle_dark = callbacks.on_toggle_dark;
    let dark_btn = Button::new("neo-titlebar-mode-toggle")
        .ghost()
        .icon(if props.is_dark {
            Lucide::Moon
        } else {
            Lucide::Sun
        })
        .tooltip(if props.is_dark {
            to_shared(rust_i18n::t!("neo_chrome.titlebar.to_light"))
        } else {
            to_shared(rust_i18n::t!("neo_chrome.titlebar.to_dark"))
        })
        .when_some(on_toggle_dark, |btn, cb| {
            btn.on_click(move |click: &ClickEvent, window, cx| {
                let origin = (!click.is_keyboard()).then(|| click.position());
                cb(origin, window, cx);
            })
        });

    let right = h_flex()
        .flex_1()
        .when(!document, |row| row.min_w_0())
        .h_full()
        .justify_end()
        .child(
            keeps_the_press(h_flex())
                .items_center()
                .gap(rems(0.125))
                .mr(if is_mac { rems(0.75) } else { rems(0.375) })
                .children(props.extra_right)
                .when(mode_toggle, |row| row.child(dark_btn)),
        );

    let system_hit_test = cfg!(target_os = "windows");
    let caption_buttons = if is_mac {
        Vec::new()
    } else {
        vec![
            render_caption_button(
                "neo-titlebar-minimize",
                Lucide::Minus,
                WindowControlArea::Min,
                false,
                callbacks.on_minimize,
                system_hit_test,
                window,
                cx,
            ),
            render_caption_button(
                "neo-titlebar-maximize",
                if window.is_maximized() {
                    Lucide::Copy
                } else {
                    Lucide::Square
                },
                WindowControlArea::Max,
                false,
                callbacks.on_maximize,
                system_hit_test,
                window,
                cx,
            ),
            render_caption_button(
                "neo-titlebar-close",
                Lucide::X,
                WindowControlArea::Close,
                true,
                callbacks.on_close,
                system_hit_test,
                window,
                cx,
            ),
        ]
    };

    h_flex()
        .id("neo-title-bar")
        .h(NEO_TITLEBAR_HEIGHT)
        .w_full()
        .flex_shrink_0()
        .text_color(sidebar_fg)
        .child(
            moves_the_window(
                h_flex()
                    .id("neo-titlebar-drag")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_3()
                    .window_control_area(WindowControlArea::Drag),
                window,
                cx,
            )
            .test_support()
            .child(left)
            .child(middle)
            .child(right),
        )
        .children(caption_buttons)
}

/// Lets the empty part of the bar move the window, and a double click on it
/// maximize the window or put it back. Windows does both itself, from the
/// bar's [`WindowControlArea::Drag`]; Linux and macOS (with the app owning
/// the title bar, as `TitleBar::window_options` asks) leave it to the app.
/// A press that a control in the bar keeps ([`keeps_the_press`]) or whose
/// default it prevents does not move the window.
fn moves_the_window(strip: Stateful<Div>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    if cfg!(target_os = "windows") {
        return strip;
    }
    let pressed = window.use_keyed_state("neo-titlebar-pressed", cx, |_, _| false);
    let (down, up, out, moved) = (
        pressed.clone(),
        pressed.clone(),
        pressed.clone(),
        pressed.clone(),
    );
    strip
        .on_double_click(|_, window, _| {
            if cfg!(target_os = "macos") {
                // What the system settings ask for: zoom, minimize or nothing.
                window.titlebar_double_click();
            } else {
                window.zoom_window();
            }
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            let free = !window.default_prevented();
            down.update(cx, |pressed, _| *pressed = free);
        })
        .on_mouse_up(MouseButton::Left, move |_, _, cx| {
            up.update(cx, |pressed, _| *pressed = false);
        })
        .on_mouse_down_out(move |_, _, cx| {
            out.update(cx, |pressed, _| *pressed = false);
        })
        .on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
            let held = event.pressed_button == Some(MouseButton::Left) && *moved.read(cx);
            moved.update(cx, |pressed, _| *pressed = false);
            if held {
                window.start_window_move();
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn titlebar_history_computes_bounds_safely() {
        let empty = NeoTitlebarHistory::from_cursor(0, 0);
        assert_eq!(empty, NeoTitlebarHistory::new(false, false));
        assert!(!empty.any_available());

        let single = NeoTitlebarHistory::from_cursor(0, 1);
        assert_eq!(single, NeoTitlebarHistory::new(false, false));
        assert!(!single.any_available());

        let start = NeoTitlebarHistory::from_cursor(0, 3);
        assert_eq!(start, NeoTitlebarHistory::new(false, true));
        assert!(start.any_available());

        let middle = NeoTitlebarHistory::from_cursor(1, 3);
        assert_eq!(middle, NeoTitlebarHistory::new(true, true));
        assert!(middle.any_available());

        let end = NeoTitlebarHistory::from_cursor(2, 3);
        assert_eq!(end, NeoTitlebarHistory::new(true, false));
        assert!(end.any_available());

        // Out-of-bounds cursor clamps cleanly without panicking.
        let oob = NeoTitlebarHistory::from_cursor(99, 3);
        assert_eq!(oob, NeoTitlebarHistory::new(true, false));
    }

    #[::core::prelude::v1::test]
    fn titlebar_props_supports_interactive_channel_element_and_badge_fallback() {
        let base = NeoTitlebarProps::new("NeoServer", div());
        assert!(base.channel_element.is_none());
        assert!(base.channel_badge.is_none());

        let with_badge = base.channel_badge(Some(SharedString::new_static("Canary")));
        assert_eq!(with_badge.channel_badge.as_deref(), Some("Canary"));
        assert!(with_badge.channel_element.is_none());

        let with_el = with_badge.channel_element(div().into_any_element());
        assert!(with_el.channel_element.is_some());
        assert_eq!(with_el.channel_badge.as_deref(), Some("Canary"));
    }

    #[::core::prelude::v1::test]
    fn titlebar_i18n_keys_resolve_cleanly_in_zh_and_en() {
        let locale = crate::test_locale("zh-CN");
        let zh_props = NeoTitlebarProps::new("NeoCraft", div()).controls_disabled(true);
        assert_eq!(zh_props.search_placeholder.as_ref(), "搜索…");
        assert!(zh_props.controls_disabled);
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.fold_sidebar"), "收起侧边栏");
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.unfold_sidebar"), "展开侧边栏");
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.back"), "后退");
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.forward"), "前进");
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.to_light"), "切换到浅色模式");
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.to_dark"), "切换到深色模式");

        locale.set("en");
        let en_props = NeoTitlebarProps::new("NeoCraft", div());
        assert_eq!(en_props.search_placeholder.as_ref(), "Search...");
        assert!(!en_props.controls_disabled);
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.fold_sidebar"), "Fold sidebar");
        assert_eq!(rust_i18n::t!("neo_chrome.titlebar.to_dark"), "Switch to dark mode");
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod shape {
    use gpui_kit::test::{TestSupportExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, InteractiveElement, IntoElement, Modifiers,
        MouseButton, ParentElement, Pixels, Point, Render, Styled, TestAppContext,
        VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{NeoTitlebarCallbacks, NeoTitlebarProps, render_neo_titlebar};

    /// A title bar as a launcher has it, or as a document window does.
    struct Bar {
        document: bool,
    }

    /// A document window's title bar with quick commands after its name.
    struct QuickBar;

    impl Render for QuickBar {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let props = NeoTitlebarProps::new("App", div().size_4())
                .navigation(false)
                .mode_toggle(false)
                .center(
                    div()
                        .id("document-name")
                        .test_support()
                        .min_w_0()
                        .truncate()
                        .child("一份名字很长很长很长很长很长很长的报告.docx"),
                )
                .push_left(crate::Button::new("quick-save").ghost().label("保存"))
                .push_left(crate::Button::new("quick-undo").ghost().label("撤销"))
                .push_right(crate::Button::new("search").ghost().label("搜索"));
            div()
                .w_full()
                .child(render_neo_titlebar(props, NeoTitlebarCallbacks::new(), window, cx))
        }
    }

    impl Render for Bar {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let props = NeoTitlebarProps::new("App", div().size_4());
            let props = if self.document {
                props
                    .navigation(false)
                    .mode_toggle(false)
                    .center(div().id("document-name").test_support().child("报告.docx"))
            } else {
                props
            };
            let callbacks = NeoTitlebarCallbacks::new();
            div()
                .w_full()
                .child(render_neo_titlebar(props, callbacks, window, cx))
        }
    }

    async fn open(document: bool, cx: &mut TestAppContext) -> AnyWindowHandle {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(1100.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(|_| Bar { document }),
                )
            })
            .await
            .expect("open test window");
        window
    }

    #[gpui_kit::test]
    async fn a_launcher_keeps_every_control(cx: &mut TestAppContext) {
        let window = open(false, cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            for id in [
                "neo-titlebar-fold-sidebar",
                "neo-titlebar-go-back",
                "neo-titlebar-mode-toggle",
            ] {
                assert!(window.try_find(id).is_some(), "{id} shows");
            }
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn a_document_window_shows_its_name_in_place_of_navigation(cx: &mut TestAppContext) {
        let window = open(true, cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            for id in [
                "neo-titlebar-fold-sidebar",
                "neo-titlebar-go-back",
                "neo-titlebar-go-forward",
                "neo-titlebar-mode-toggle",
            ] {
                assert!(window.try_find(id).is_none(), "{id} is left out");
            }
            assert!(window.try_find("document-name").is_some());
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn quick_commands_keep_their_room_when_the_window_narrows(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(480.), px(120.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| QuickBar),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let save = window.find("quick-save").bounds();
            let undo = window.find("quick-undo").bounds();
            let search = window.find("search").bounds();
            let name = window.find("document-name").bounds();
            // In order, none cut off: the name gave up its room instead.
            assert!(save.right() <= undo.left());
            assert!(undo.right() <= name.left());
            assert!(name.right() <= search.left());
            assert!(search.size.width > px(0.));
            assert!(window.viewport_size().width >= search.right());
        })
        .expect("window is open");
    }

    /// Presses at `at`, moves a pixel with the button still down, and lets go:
    /// the smallest drag there is.
    fn press_and_drift(window: AnyWindowHandle, at: Point<Pixels>, cx: &mut TestAppContext) {
        let mut visual = VisualTestContext::from_window(window, cx);
        let drift = point(at.x + px(1.), at.y);
        visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        visual.simulate_mouse_move(drift, Some(MouseButton::Left), Modifiers::default());
        visual.simulate_mouse_up(drift, MouseButton::Left, Modifiers::default());
    }

    /// A point on the bar with nothing on it: the right of a document bar,
    /// short of its window buttons.
    #[cfg(not(target_os = "windows"))]
    fn empty_part(window: AnyWindowHandle, cx: &mut TestAppContext) -> Point<Pixels> {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let strip = window.find("neo-titlebar-drag").bounds();
            point(strip.right() - px(30.), strip.center().y)
        })
        .expect("window is open")
    }

    // The test platform's `start_window_move`, `minimize` and `zoom` are
    // `unimplemented!()`, so reaching one shows up as this panic.

    #[cfg(not(target_os = "windows"))]
    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    async fn a_drag_on_the_empty_bar_moves_the_window(cx: &mut TestAppContext) {
        let window = open(true, cx).await;
        let at = empty_part(window, cx);
        press_and_drift(window, at, cx);
    }

    #[gpui_kit::test]
    async fn a_drag_that_starts_on_a_button_does_not_move_the_window(cx: &mut TestAppContext) {
        let window = open(false, cx).await;
        let at = cx
            .update_window(window, |_, window, cx| {
                window.render_frame(cx);
                window.find("neo-titlebar-go-back").bounds().center()
            })
            .expect("window is open");
        press_and_drift(window, at, cx);
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .expect("the window is still there, unmoved");
    }

    // Linux only: on macOS the double click asks the system
    // (`titlebar_double_click`), which the test platform answers with nothing.
    #[cfg(target_os = "linux")]
    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    async fn a_double_click_on_the_empty_bar_zooms_the_window(cx: &mut TestAppContext) {
        use gpui_kit::{MouseDownEvent, MouseUpEvent};

        let window = open(true, cx).await;
        let at = empty_part(window, cx);
        let mut visual = VisualTestContext::from_window(window, cx);
        for count in [1, 2] {
            visual.simulate_event(MouseDownEvent {
                position: at,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: count,
                first_mouse: false,
            });
            visual.simulate_event(MouseUpEvent {
                position: at,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: count,
            });
        }
    }

    #[cfg(target_os = "linux")]
    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    async fn the_minimize_button_minimizes_by_itself_on_linux(cx: &mut TestAppContext) {
        let window = open(true, cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("neo-titlebar-minimize", cx);
        })
        .expect("window is open");
    }

    #[cfg(target_os = "linux")]
    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    async fn the_maximize_button_zooms_by_itself_on_linux(cx: &mut TestAppContext) {
        let window = open(true, cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("neo-titlebar-maximize", cx);
        })
        .expect("window is open");
    }

    #[cfg(target_os = "linux")]
    #[gpui_kit::test]
    async fn the_close_button_closes_by_itself_on_linux(cx: &mut TestAppContext) {
        let window = open(true, cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("neo-titlebar-close", cx);
        })
        .expect("window is open");
        cx.run_until_parked();
        assert!(
            cx.update_window(window, |_, _, _| ()).is_err(),
            "the window is gone"
        );
    }

    #[gpui_kit::test]
    async fn the_search_opener_is_a_named_button(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let window = open(false, cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let search = window.find("neo-titlebar-search");
            assert_eq!(search.role(), Some(gpui_kit::Role::Button));
            assert_eq!(
                search.label(),
                Some(rust_i18n::t!("neo_chrome.titlebar.search_placeholder").as_ref())
            );
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn the_window_buttons_are_named(cx: &mut TestAppContext) {
        if cfg!(target_os = "macos") {
            // The system's traffic lights stand in for them there.
            return;
        }
        let _locale = crate::test_locale("en");
        let window = open(true, cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let named = |id: &'static str| window.find(id).label().map(str::to_owned);
            assert_eq!(
                named("neo-titlebar-minimize").as_deref(),
                Some(rust_i18n::t!("neo_chrome.titlebar.minimize").as_ref())
            );
            assert_eq!(
                named("neo-titlebar-maximize").as_deref(),
                Some(rust_i18n::t!("neo_chrome.titlebar.maximize").as_ref())
            );
            assert_eq!(
                named("neo-titlebar-close").as_deref(),
                Some(rust_i18n::t!("neo_chrome.titlebar.close").as_ref())
            );
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod keys {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::assets::IconName as Lucide;
    use gpui_kit::test::{TestSupportExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, FocusHandle, InteractiveElement, IntoElement,
        ParentElement, Render, Styled, TestAppContext, Window, WindowBounds, WindowControlArea,
        WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{
        NeoTitlebarCallbacks, NeoTitlebarProps, render_caption_button, render_neo_titlebar,
    };

    /// A launcher's title bar over a page, and what its buttons were asked to do.
    struct Bar {
        page: FocusHandle,
        pressed: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Render for Bar {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let log = |what: &'static str| {
                let pressed = self.pressed.clone();
                move |_: &mut Window, _: &mut gpui_kit::App| pressed.borrow_mut().push(what)
            };
            let callbacks = NeoTitlebarCallbacks::new()
                .on_open_search(log("search"))
                .on_minimize(log("minimize"))
                .on_maximize(log("maximize"))
                .on_close(log("close"));
            let props = NeoTitlebarProps::new("App", div().size_4());
            div()
                .size_full()
                .child(render_neo_titlebar(props, callbacks, window, cx))
                .child(
                    div()
                        .id("page")
                        .track_focus(&self.page)
                        .test_support()
                        .size_full(),
                )
        }
    }

    /// A window button the system answers the pointer for, as on Windows.
    struct SystemButton {
        page: FocusHandle,
    }

    impl Render for SystemButton {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(div().h(px(40.)).flex().child(render_caption_button(
                    "neo-titlebar-maximize",
                    Lucide::Square,
                    WindowControlArea::Max,
                    false,
                    None,
                    true,
                    window,
                    cx,
                )))
                .child(
                    div()
                        .id("page")
                        .track_focus(&self.page)
                        .test_support()
                        .size_full(),
                )
        }
    }

    async fn open<V: Render>(
        cx: &mut TestAppContext,
        view: impl FnOnce(&mut Context<V>) -> V + 'static,
    ) -> (AnyWindowHandle, gpui_kit::Entity<V>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let entity = cx.new(view);
        let shown = entity.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(1100.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, _| shown,
                )
            })
            .await
            .expect("open test window");
        (window, entity)
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        cx.run_until_parked();
    }

    fn focused(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.find(id).focused() == Some(true)
        })
        .expect("window is open")
    }

    /// Presses Tab until `id` has the focus, as someone at the keyboard does.
    fn tab_to(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..12 {
            if focused(id, window, cx) {
                return;
            }
            press("tab", window, cx);
        }
        panic!("Tab never reached {id}");
    }

    #[gpui_kit::test]
    async fn the_search_and_the_window_buttons_are_pressed_from_the_keyboard(
        cx: &mut TestAppContext,
    ) {
        if cfg!(target_os = "macos") {
            // The system's traffic lights stand in for the window buttons.
            return;
        }
        let pressed = Rc::new(RefCell::new(Vec::new()));
        let log = pressed.clone();
        let (window, _) = open(cx, move |cx| Bar {
            page: cx.focus_handle(),
            pressed: log,
        })
        .await;
        tab_to("neo-titlebar-search", window, cx);
        press("enter", window, cx);
        tab_to("neo-titlebar-minimize", window, cx);
        press("space", window, cx);
        press("tab", window, cx);
        assert!(focused("neo-titlebar-maximize", window, cx));
        press("enter", window, cx);
        press("tab", window, cx);
        assert!(focused("neo-titlebar-close", window, cx));
        press("enter", window, cx);
        assert_eq!(
            *pressed.borrow(),
            ["search", "minimize", "maximize", "close"]
        );
    }

    #[gpui_kit::test]
    async fn a_click_on_a_window_button_leaves_the_focus_where_it_was(cx: &mut TestAppContext) {
        if cfg!(target_os = "macos") {
            return;
        }
        let pressed = Rc::new(RefCell::new(Vec::new()));
        let log = pressed.clone();
        let (window, bar) = open(cx, move |cx| Bar {
            page: cx.focus_handle(),
            pressed: log,
        })
        .await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("page", cx);
            window.click("neo-titlebar-maximize", cx);
            window.render_frame(cx);
            assert!(bar.read(cx).page.is_focused(window), "the page keeps it");
        })
        .expect("window is open");
        assert_eq!(*pressed.borrow(), ["maximize"]);
    }

    #[gpui_kit::test]
    async fn where_the_system_answers_the_pointer_the_button_leaves_it_alone(
        cx: &mut TestAppContext,
    ) {
        let (window, view) = open(cx, |cx| SystemButton {
            page: cx.focus_handle(),
        })
        .await;
        // Zooming the test window would panic: a click asks the button for
        // nothing, the system having answered it already.
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click("page", cx);
            window.click("neo-titlebar-maximize", cx);
            window.render_frame(cx);
            assert!(view.read(cx).page.is_focused(window), "the page keeps it");
        })
        .expect("window is open");
    }

    // The test platform's `zoom` is `unimplemented!()`, so reaching it shows
    // up as this panic.
    #[gpui_kit::test]
    #[should_panic(expected = "not implemented")]
    async fn where_the_system_answers_the_pointer_the_keyboard_still_presses_the_button(
        cx: &mut TestAppContext,
    ) {
        let (window, _) = open(cx, |cx| SystemButton {
            page: cx.focus_handle(),
        })
        .await;
        tab_to("neo-titlebar-maximize", window, cx);
        press("enter", window, cx);
    }
}
