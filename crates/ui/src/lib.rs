// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! neo-ui's controls, window chrome and shell motion.
//!
//! Each control is one of the kit's unstyled controls (`gpui_kit::base`),
//! which owns how it behaves, dressed here in neo-ui's own styling: heights,
//! paddings, radii, states and motion all come from `neo_look`, so they follow
//! the chosen `Look`. The shell pieces ([`chrome`], [`settings`]) and the
//! shell motion (`MotionStage`, `SidebarFold`, `OverlayMotion`, `ThemeReveal`)
//! are built from the same parts.
//!
//! `use neo_ui::prelude::*;` brings in the traits and the common controls.
//! The rest is grouped by what it is for: [`menu`], [`icon`], [`input`],
//! [`markdown`], [`chat`], [`motion`], [`reveal`], [`scroll`], [`shortcut`],
//! [`focus`], [`select`](mod@select), [`slider`](mod@slider), [`split`], [`chrome`] (the
//! window chrome, with the options a window drawing its own title bar opens
//! with) and [`settings`] (the settings pages and their parts).
//! Everything that was at the root before these modules came stays there
//! too. The 0.1 paths `neo_chrome` and `neo_settings` are gone: [`HoverRow`]
//! and [`settings::Appearance`]'s own theme groups took the place of the
//! last helpers they held.

// Touchpoint for rust_i18n locale table rebuilds (`locales/ui.yml`).
rust_i18n::i18n!("locales", fallback = "en");

mod arrows;
mod button;
pub mod chat;
mod checkbox;
mod collapse;
mod colour;
mod confirm;
mod contrast;
mod copy;
mod error_localize;
mod field;
pub mod format;
pub mod grid;
mod hover_row;
pub mod input;
mod kbd;
pub mod markdown;
pub mod motion;
mod overlay_motion;
mod overlays;
mod page_tabs;
mod progress;
mod question;
pub mod reveal;
pub mod ribbon;
mod save_bar;
pub mod scroll;
mod search_field;
mod segmented;
pub mod select;
mod sheet_tabs;
mod sidebar_fold;
pub mod slider;
pub mod split;
mod states;
mod surface;
mod switch;
mod tag;
mod thumbnails;
mod zoom;

mod dialog;
mod skeleton;
mod spinner;
mod toast;

pub mod chrome;
pub mod focus;
pub mod icon;
pub mod menu;
pub mod prelude;
pub mod settings;
pub mod shortcut;

neo_i18n::define_crate_text_macro!(ui_text);

pub use button::Button;
pub use chat::{
    ChatAvatar, ChatList, ChatListState, ChatMessage, ChatRole, PromptAttachment, PromptInput,
    PromptInputEvent, PromptInputState,
};
pub use checkbox::{Checkbox, CheckboxState};
pub use collapse::CollapsibleSection;
pub use colour::{
    AlphaPicked, ColourMenu, ColourPick, ColourPicked, ColourPicker, ColourSource, ColourSwatches,
    theme_shades,
};
pub use confirm::Confirm;
pub use copy::{Copied, CopyButton};
pub use error_localize::{
    BackendErrorKind, LocalizedError, localize_backend_error, localize_backend_error_kind,
};
pub use field::{Field, FieldControl, FieldSet, field, field_grid, field_set, fields};
pub use hover_row::{HoverRow, RowHover, RowSurface};
pub use input::{Input, Textarea};
pub use kbd::{
    format_shortcut_chord, format_shortcut_chord_for, kbd, with_shortcut, with_shortcut_for,
};
pub use markdown::{Markdown, MarkdownState};
#[doc(hidden)]
pub use motion::MotionStageElement;
pub use motion::{
    MotionDirection, MotionStage, RAPID_KEY_CHANGE_WINDOW, SmoothColor, TAB_STAGE_DISTANCE,
    transition_color,
};
pub use overlay_motion::{OverlayMotion, OverlayPhase};
pub use overlays::{
    ContextMenuArea, ContextMenuExt, DropdownMenu, DropdownMenuPopover, Menu, MenuItem, PointMenu,
    Popover, PopoverPanel, Tooltip, menu_picker, more_button, tooltip, track_open_row,
};
pub use page_tabs::{PageTab, PageTabs, PageTabsVariant};
pub use progress::Progress;
pub use question::Question;
pub use reveal::{
    BACKDROP_SETTLE, RevealOrigin, THEME_REVEAL, ThemeReveal, reveal_backdrop_alpha,
    reveal_should_run,
};
pub use save_bar::SaveBar;
pub use scroll::{
    ScrollWheelObserver, SmoothScroll, SmoothScrollExt, SmoothScrollable, SmoothUniformListExt,
    SmoothUniformScroll, SmoothWheel, observe_scroll_wheel,
};
pub use search_field::SearchField;
pub use segmented::{Choice, Segmented};
pub use select::{ComboBox, ComboFilter, Select, SelectOption, SelectSize};
pub use sheet_tabs::{SheetTab, SheetTabs};
pub use sidebar_fold::{SidebarFold, SidebarFoldSample};
pub use slider::Slider;
pub use states::{ClearFiltersButton, EmptyState, ErrorState, InlineErrorAlert, StateVariant};
pub use surface::{floating, inset, separator};
pub use switch::Switch;
pub use tag::Tag;
pub use thumbnails::{ThumbnailAxis, ThumbnailDelegate, ThumbnailEvent, ThumbnailList};
pub use zoom::{ZoomControl, fraction_to_zoom, zoom_to_fraction};

pub use dialog::{Dialog, DialogFooter, DialogHandle};
pub use skeleton::{Skeleton, SkeletonGroup};
pub use spinner::Spinner;
pub use toast::{Toast, ToastKind};

/// What a popover or a menu needs of the thing that opens it: to show that
/// it is open. [`Button`], [`ribbon::RibbonButton`], [`Choice`] and
/// [`chrome::ChannelPill`] have it.
pub use gpui_kit::component::Selectable;

use std::time::Duration;

use gpui_kit::{
    Action, App, BoxShadow, ElementId, FocusHandle, KeyBinding, StyleRefinement, Styled as _,
    Window, point, px,
};

/// Unified duration (in milliseconds) that transient UI feedback banners and
/// copy/saved confirmations remain visible before resetting.
pub const FEEDBACK_DEBOUNCE_MS: u64 = 1600;

/// Unified [`Duration`] equivalent of [`FEEDBACK_DEBOUNCE_MS`].
pub const FEEDBACK_DEBOUNCE: Duration = Duration::from_millis(FEEDBACK_DEBOUNCE_MS);

/// Builds a cross-platform primary-modifier [`KeyBinding`] (`Cmd` on macOS,
/// `Ctrl` on Windows/Linux) using `cx.platform_info().is_mac()`.
///
/// Note: `gpui_kit::KeyBinding::new("secondary-...")` panics because
/// `Keystroke::parse` has no host OS context; this helper selects `"cmd-..."`
/// vs `"ctrl-..."` safely without panicking.
pub fn primary_shortcut<A: Action>(
    mac: &'static str,
    other: &'static str,
    action: A,
    context: Option<&str>,
    cx: &App,
) -> KeyBinding {
    KeyBinding::new(if cx.platform_info().is_mac() { mac } else { other }, action, context)
}

/// Serializes the tests that set or read the locale. `rust_i18n` and the kit
/// each keep one locale for the whole process, and `cargo test` runs this
/// crate's tests on several threads of that one process.
#[cfg(test)]
static TEST_LOCALE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The locale a test runs in, held until it is dropped: [`test_locale`].
#[cfg(test)]
pub(crate) struct TestLocale {
    previous: String,
    _lock: std::sync::MutexGuard<'static, ()>,
}

#[cfg(test)]
impl TestLocale {
    /// Switches to another locale partway through the test, still holding it.
    pub(crate) fn set(&self, locale: &str) {
        neo_i18n::set_locale(locale);
    }
}

#[cfg(test)]
impl Drop for TestLocale {
    fn drop(&mut self) {
        // Runs before the lock is let go, so the next test starts from the
        // locale this one found.
        neo_i18n::set_locale(&self.previous);
    }
}

/// Runs the rest of a test in `locale`, for `rust_i18n` and the kit alike.
/// Every test that draws text and checks it, or sets a locale, takes this
/// first: another test changing the locale in between would otherwise make
/// the text drawn and the text expected come from two locales.
#[cfg(test)]
pub(crate) fn test_locale(locale: &str) -> TestLocale {
    let lock = TEST_LOCALE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let previous = neo_i18n::current_locale();
    neo_i18n::set_locale(locale);
    TestLocale {
        previous,
        _lock: lock,
    }
}

/// One colour laid over another at a part of its strength: what the web's
/// `color-mix` does.
pub(crate) use neo_look::mix as mixed;

/// The track a value moves along, the part not yet reached: a progress
/// bar's, a slider's and the zoom control's alike, one quiet grey (the
/// look's `skeleton`, which reads on the page and on a card in every look).
pub(crate) fn track(cx: &gpui_kit::App) -> gpui_kit::Hsla {
    use gpui_kit::component::ActiveTheme as _;
    cx.theme().skeleton
}

/// The focus ring drawn inside a control's edge, for `focus_visible`: for a
/// control where the ring outside it would be cut off, such as a row of a
/// scrolled list or a button at the window's edge. It is the edge a field
/// wears, [`neo_look::FOCUS_EDGE`] thick, and the line
/// [`focus::Ring::Edge`](crate::focus) draws.
pub(crate) fn ring_inside(ring: gpui_kit::Hsla) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |style| {
        style.shadow(vec![BoxShadow {
            color: ring,
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: neo_look::FOCUS_EDGE,
            inset: true,
        }])
    }
}

/// The focus a control keeps under its id, and whether it should wear the
/// ring: it has the focus, and the keyboard is what moved it there (the web's
/// `focus-visible`).
pub fn keyboard_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> (FocusHandle, bool) {
    let focus = window
        .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
    (focus, ringed)
}

/// The 0.1 paths `neo_chrome` and `neo_settings`, and the last four helpers
/// they held, are gone in 0.3; each of these fails to build, so that none
/// of them comes back by mistake.
///
/// ```compile_fail,E0432
/// use neo_ui::neo_chrome::hover_progress;
/// ```
///
/// ```compile_fail,E0432
/// use neo_ui::neo_chrome::track_hover;
/// ```
///
/// ```compile_fail,E0432
/// use neo_ui::neo_settings::neo_chrome_row_state;
/// ```
///
/// ```compile_fail,E0432
/// use neo_ui::neo_settings::neo_theme_grid_columns;
/// ```
///
/// What took their place builds:
///
/// ```
/// use neo_ui::HoverRow;
/// use neo_ui::settings::{Appearance, nav_row};
/// ```
#[cfg(doctest)]
struct RemovedIn0_3;
