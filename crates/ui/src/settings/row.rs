// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One setting of a settings page ([`SettingRow`]): its name, a line under
//! it, and the control that sets it, side by side on a wide page or one
//! under the other, as NCL's `appearance::named` and its rows lay them out.

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{BODY, CAPTION, CONTROL};

/// How a row lays out its name and its control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Layout {
    /// One under the other, the control as wide as it is.
    #[default]
    Narrow,
    /// Side by side, the name at the left and the control at the right.
    Wide,
    /// One under the other always, the control across the row.
    Stacked,
}

/// One setting: its name, an optional line under it ([`Self::note`]) and the
/// control that sets it ([`Self::control`]). On a wide page ([`Self::wide`])
/// the name stands at the left of the control; else above it, as it does
/// always when [`Self::stacked`], for choices that need the row's width.
/// Without a control it is the name and the note alone.
///
/// ```ignore
/// SettingRow::new("Check for updates")
///     .note("Downloads in the background, installs on the next start.")
///     .control(Switch::new("auto-update").checked(on))
///     .wide(wide)
/// ```
#[derive(IntoElement)]
pub struct SettingRow {
    label: SharedString,
    note: Option<SharedString>,
    control: Option<AnyElement>,
    layout: Layout,
    style: StyleRefinement,
}

impl SettingRow {
    /// The setting called `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            note: None,
            control: None,
            layout: Layout::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The line under its name, saying more of what it does.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The line under its name, if there is one.
    pub(crate) fn note_opt(mut self, note: Option<SharedString>) -> Self {
        self.note = note;
        self
    }

    /// The control that sets it.
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }

    /// Whether the page is wide enough for the name and the control to
    /// share the row ([`super::WIDE_REMS`]); one under the other if not.
    pub fn wide(mut self, wide: bool) -> Self {
        self.layout = if wide { Layout::Wide } else { Layout::Narrow };
        self
    }

    /// The control under the name, across the row, however wide the page.
    pub fn stacked(mut self) -> Self {
        self.layout = Layout::Stacked;
        self
    }

    /// The row itself, as a [`Div`]: what the deprecated
    /// `neo_setting_named`, `neo_setting_row` and `neo_setting_stacked`
    /// returned.
    pub(crate) fn into_div(self, cx: &App) -> Div {
        let quiet = cx.theme().muted_foreground;
        let said = v_flex()
            .min_w_0()
            .gap(rems(0.125))
            .child(
                div()
                    .text_size(BODY)
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.label),
            )
            .children(self.note.map(|note| {
                div()
                    .text_size(CAPTION)
                    .line_height(relative(1.625))
                    .text_color(quiet)
                    .child(note)
            }));
        let mut row = match (self.control, self.layout) {
            (None, _) => said,
            (Some(control), Layout::Wide) => h_flex()
                .w_full()
                .items_start()
                .gap_3()
                .child(said.flex_1().min_h(CONTROL).justify_center())
                .child(div().flex_shrink_0().child(control)),
            (Some(control), Layout::Narrow) => v_flex()
                .w_full()
                .items_start()
                .gap_3()
                .child(said)
                .child(control),
            (Some(control), Layout::Stacked) => {
                v_flex().w_full().gap_3().child(said).child(control)
            }
        };
        row.style().refine(&self.style);
        row
    }
}

impl Styled for SettingRow {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_div(cx)
    }
}

// The 0.1 names, kept for one release: `neo_ui::neo_settings` re-exports them.

/// Setting title and optional explanatory line underneath.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::SettingRow::new(label).note(..)`"
)]
pub fn neo_setting_named(label: SharedString, note: Option<SharedString>, cx: &App) -> Div {
    SettingRow::new(label).note_opt(note).into_div(cx)
}

/// Responsive one-line setting row: label on the left aligned with the control
/// on the right when `wide` is `true`, stacked vertically on narrow layouts.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).wide(wide)`"
)]
pub fn neo_setting_row(
    label: SharedString,
    note: Option<SharedString>,
    control: impl IntoElement,
    wide: bool,
    cx: &App,
) -> Div {
    SettingRow::new(label)
        .note_opt(note)
        .control(control)
        .wide(wide)
        .into_div(cx)
}

/// Setting whose choices always stack cleanly underneath its title.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).stacked()`"
)]
pub fn neo_setting_stacked(
    label: SharedString,
    note: Option<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> Div {
    SettingRow::new(label)
        .note_opt(note)
        .control(control)
        .stacked()
        .into_div(cx)
}

#[cfg(test)]
mod tests {
    use super::{Layout, SettingRow};

    #[::core::prelude::v1::test]
    fn a_row_is_wide_narrow_or_stacked_as_it_is_told_last() {
        let row = SettingRow::new("Size").note("How large");
        assert_eq!(row.label.as_ref(), "Size");
        assert_eq!(row.note.as_deref(), Some("How large"));
        assert!(row.control.is_none());
        assert_eq!(row.layout, Layout::Narrow);
        assert_eq!(row.wide(true).layout, Layout::Wide);
        assert_eq!(SettingRow::new("Size").wide(false).layout, Layout::Narrow);
        assert_eq!(
            SettingRow::new("Size").wide(true).stacked().layout,
            Layout::Stacked
        );
        assert_eq!(
            SettingRow::new("Size").stacked().wide(true).layout,
            Layout::Wide
        );
        assert!(
            SettingRow::new("Size")
                .control(gpui_kit::div())
                .control
                .is_some()
        );
    }
}

// Kept apart from `tests`, which would otherwise see GPUI's `test` attribute
// beside `#[gpui_kit::test]`.
#[cfg(test)]
mod shown {
    use gpui_kit::test::{TestSupportExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, InteractiveElement, IntoElement,
        ParentElement, Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div,
        px, size,
    };
    use neo_look::{Look, Motion};

    use super::SettingRow;

    /// A control to find.
    fn control(id: &'static str) -> impl IntoElement {
        div().id(id).test_support().w(px(120.)).h(px(24.))
    }

    /// The rows each way, and the same rows drawn by the 0.1 functions.
    struct Page;

    impl Render for Page {
        #[allow(deprecated)]
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            use super::{neo_setting_row, neo_setting_stacked};

            div()
                .w(px(600.))
                .flex()
                .flex_col()
                .child(
                    SettingRow::new("Wide")
                        .note("Side by side")
                        .control(control("wide"))
                        .wide(true),
                )
                .child(SettingRow::new("Narrow").control(control("narrow")))
                .child(
                    SettingRow::new("Stacked")
                        .control(control("stacked"))
                        .stacked(),
                )
                .child(neo_setting_row(
                    "Old wide".into(),
                    None,
                    control("old-wide"),
                    true,
                    cx,
                ))
                .child(neo_setting_stacked(
                    "Old stacked".into(),
                    None,
                    control("old-stacked"),
                    cx,
                ))
        }
    }

    async fn open(cx: &mut TestAppContext) -> AnyWindowHandle {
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
                            size(px(800.), px(600.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page),
                )
            })
            .await
            .expect("open test window");
        window
    }

    #[gpui_kit::test]
    async fn a_wide_row_puts_its_control_at_the_right_a_narrow_one_under_its_name(
        cx: &mut TestAppContext,
    ) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let left = |id: &'static str| window.find(id).bounds().left();
            let width = |id: &'static str| window.find(id).bounds().size.width;
            // At the right of the 600px page, its 120px.
            assert_eq!(left("wide"), px(480.));
            assert_eq!(left("old-wide"), px(480.));
            // Under its name, at the left.
            assert_eq!(left("narrow"), px(0.));
            assert_eq!(left("stacked"), px(0.));
            assert_eq!(left("old-stacked"), px(0.));
            // Stacked, it is stretched across the row, as the 0.1 one was.
            assert_eq!(width("stacked"), width("old-stacked"));
        })
        .expect("window is open");
    }
}
