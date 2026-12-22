// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What neo-ui says it exports, held to it by the compiler: the prelude,
//! imported beside `gpui_kit::*` as an app does, and each module. A name
//! that is missing, or that the prelude shares with `gpui_kit::*`, does not
//! build.

use std::any::type_name;

use gpui_kit::*;
use neo_ui::prelude::*;

/// Its traits, by name: only a bound that is never met is asked of them.
#[allow(dead_code)]
fn prelude_traits<T>()
where
    T: DropdownMenu
        + ContextMenuExt
        + SmoothScrollExt
        + SmoothUniformListExt
        + Selectable
        + ActiveTheme
        + StyledExt
        + TypeScale
        + FluentBuilder,
{
}

#[::core::prelude::v1::test]
fn the_prelude_brings_neo_uis_own_controls() {
    let controls = [
        type_name::<Button>(),
        type_name::<Checkbox>(),
        type_name::<Choice>(),
        type_name::<ClearFiltersButton>(),
        type_name::<CollapsibleSection>(),
        type_name::<ColourPicker>(),
        type_name::<Confirm>(),
        type_name::<CopyButton>(),
        type_name::<Dialog>(),
        type_name::<DialogFooter>(),
        type_name::<EmptyState>(),
        type_name::<ErrorState>(),
        type_name::<Field>(),
        type_name::<FieldSet>(),
        type_name::<InlineErrorAlert>(),
        type_name::<Input>(),
        type_name::<PageTab>(),
        type_name::<PageTabs>(),
        type_name::<PageTabsVariant>(),
        type_name::<PointMenu>(),
        type_name::<Popover>(),
        type_name::<Progress>(),
        type_name::<Question>(),
        type_name::<SaveBar>(),
        type_name::<SearchField>(),
        type_name::<Segmented>(),
        type_name::<Skeleton>(),
        type_name::<SkeletonGroup>(),
        type_name::<Spinner>(),
        type_name::<StateVariant>(),
        type_name::<Switch>(),
        type_name::<Tag>(),
        type_name::<Textarea>(),
        type_name::<Toast>(),
        type_name::<ToastKind>(),
        type_name::<Tooltip>(),
    ];
    for control in controls {
        assert!(control.starts_with("neo_ui::"), "{control} is not neo-ui's");
    }
    // The kit's, under the names neo-ui's controls take them by.
    assert_eq!(
        type_name::<CheckboxState>(),
        type_name::<gpui_kit::base::CheckboxState>()
    );
    assert_eq!(
        type_name::<Icon>(),
        type_name::<gpui_kit::component::Icon>()
    );
    assert_eq!(
        type_name::<IconName>(),
        type_name::<gpui_kit::assets::IconName>()
    );

    // Its functions, type-checked but not run.
    let _draw = |window: &mut Window, cx: &mut App| {
        let _ = (h_flex(), v_flex(), fields(), field_grid(window));
        let _ = (field().label("名字"), field_set("账户"));
        let _ = (floating(cx), inset(cx), separator(cx), tooltip("设置"));
    };
}

/// The modules hold the items the crate root has held: the same items,
/// not copies.
#[::core::prelude::v1::test]
fn each_module_names_the_roots_items() {
    use neo_ui::{icon, input, menu, motion, reveal, scroll};

    let same = [
        (type_name::<menu::Menu>(), type_name::<neo_ui::Menu>()),
        (
            type_name::<menu::MenuItem>(),
            type_name::<neo_ui::MenuItem>(),
        ),
        (
            type_name::<menu::PointMenu>(),
            type_name::<neo_ui::PointMenu>(),
        ),
        (
            type_name::<menu::DropdownMenuPopover<Button>>(),
            type_name::<neo_ui::DropdownMenuPopover<Button>>(),
        ),
        (
            type_name::<menu::Side>(),
            type_name::<gpui_kit::component::Side>(),
        ),
        (
            type_name::<icon::Icon>(),
            type_name::<gpui_kit::component::Icon>(),
        ),
        (type_name::<input::Input>(), type_name::<neo_ui::Input>()),
        (
            type_name::<input::Textarea>(),
            type_name::<neo_ui::Textarea>(),
        ),
        (
            type_name::<input::SearchField>(),
            type_name::<neo_ui::SearchField>(),
        ),
        // What an app holds today from the kit's component crate.
        (
            type_name::<input::InputState>(),
            type_name::<gpui_kit::component::input::InputState>(),
        ),
        (
            type_name::<input::TextareaState>(),
            type_name::<gpui_kit::component::input::TextareaState>(),
        ),
        (
            type_name::<input::InputEvent>(),
            type_name::<gpui_kit::component::input::InputEvent>(),
        ),
        (
            type_name::<input::Position>(),
            type_name::<gpui_kit::component::input::Position>(),
        ),
        (
            type_name::<input::InputEditorStyle>(),
            type_name::<gpui_kit::base::input::InputEditorStyle>(),
        ),
        (
            type_name::<motion::MotionStage>(),
            type_name::<neo_ui::MotionStage>(),
        ),
        (
            type_name::<motion::MotionDirection>(),
            type_name::<neo_ui::MotionDirection>(),
        ),
        (
            type_name::<motion::MotionStageElement>(),
            type_name::<neo_ui::MotionStageElement>(),
        ),
        (
            type_name::<motion::SmoothColor>(),
            type_name::<neo_ui::SmoothColor>(),
        ),
        (
            type_name::<motion::OverlayMotion>(),
            type_name::<neo_ui::OverlayMotion>(),
        ),
        (
            type_name::<motion::OverlayPhase>(),
            type_name::<neo_ui::OverlayPhase>(),
        ),
        (
            type_name::<motion::SidebarFold>(),
            type_name::<neo_ui::SidebarFold>(),
        ),
        (
            type_name::<motion::SidebarFoldSample>(),
            type_name::<neo_ui::SidebarFoldSample>(),
        ),
        (
            type_name::<motion::TransitionId>(),
            type_name::<gpui_kit::base::TransitionId>(),
        ),
        (
            type_name::<reveal::ThemeReveal>(),
            type_name::<neo_ui::ThemeReveal>(),
        ),
        (
            type_name::<reveal::RevealOrigin>(),
            type_name::<neo_ui::RevealOrigin>(),
        ),
        (
            type_name::<scroll::SmoothScroll>(),
            type_name::<neo_ui::SmoothScroll>(),
        ),
        (
            type_name::<scroll::SmoothUniformScroll>(),
            type_name::<neo_ui::SmoothUniformScroll>(),
        ),
        (
            type_name::<scroll::SmoothWheel>(),
            type_name::<neo_ui::SmoothWheel>(),
        ),
        (
            type_name::<scroll::ScrollWheelObserver>(),
            type_name::<neo_ui::ScrollWheelObserver>(),
        ),
    ];
    for (module, root) in same {
        assert_eq!(module, root);
    }
    assert_eq!(
        motion::RAPID_KEY_CHANGE_WINDOW,
        neo_ui::RAPID_KEY_CHANGE_WINDOW
    );
    assert_eq!(motion::TAB_STAGE_DISTANCE, neo_ui::TAB_STAGE_DISTANCE);
    assert_eq!(reveal::THEME_REVEAL, neo_ui::THEME_REVEAL);
    assert_eq!(reveal::BACKDROP_SETTLE, neo_ui::BACKDROP_SETTLE);
}

/// The four 0.1 helpers kept until the apps that still use them have moved
/// to [`neo_ui::HoverRow`] and `Appearance::extra_theme_group`, by name and
/// by the 0.1 paths they had.
#[allow(dead_code, unused_imports, deprecated)]
mod kept_until_the_apps_move {
    use neo_ui::neo_chrome::{hover_progress, track_hover};
    use neo_ui::neo_settings::appearance::neo_theme_grid_columns as _;
    use neo_ui::neo_settings::chrome::neo_chrome_row_state as _;
    use neo_ui::neo_settings::{neo_chrome_row_state, neo_theme_grid_columns};
}

/// The functions and traits the modules hold, by name.
#[allow(dead_code, unused_imports)]
mod named {
    use neo_ui::Selectable;
    use neo_ui::chrome::{
        Breadcrumb, CAPTION_WIDTH, CAPTIONS_WIDTH, ChannelPill, ChannelPopover, EntityHeader,
        EntityIcon, HeroBanner, Kpi, KpiStrip, SectionHeader, Sparkline, StatusIndicator,
        TITLEBAR_HEIGHT, TaskRow, TaskStatus, TaskStatusIcon, Titlebar, TitlebarHistory,
        monogram_initials, titlebar_options, window_options,
    };
    use neo_ui::focus::keyboard_focus;
    use neo_ui::menu::{ContextMenuExt, DropdownMenu, menu_picker, more_button, track_open_row};
    use neo_ui::motion::{Interpolate, transition_color};
    use neo_ui::reveal::{reveal_backdrop_alpha, reveal_should_run};
    use neo_ui::scroll::{
        SmoothScrollExt, SmoothScrollable, SmoothUniformListExt, observe_scroll_wheel,
    };
    use neo_ui::settings::{
        About, AboutLink, Appearance, Contact, Copied, Header, NavItem, Picked, SIDEBAR_WIDTH,
        SettingRow, Sidebar, ThemeSketch, WIDE_REMS, backdrop_kinds, nav_row, os_summary,
        search_placeholder, theme_label,
    };
    use neo_ui::shortcut::{
        format_shortcut_chord, format_shortcut_chord_for, kbd, primary_shortcut, with_shortcut,
        with_shortcut_for,
    };
}
