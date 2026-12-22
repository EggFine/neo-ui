// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a view built with neo-ui uses everywhere, in one import:
//!
//! ```ignore
//! use gpui_kit::*;
//! use neo_ui::prelude::*;
//! ```
//!
//! It holds the traits whose methods controls are built with (menus,
//! smooth scrolling, the theme, `when`), the icons and the common controls.
//! It sits beside `gpui_kit::*` without a clash: [`Menu`](crate::menu::Menu)
//! and [`MenuItem`](crate::menu::MenuItem), whose names GPUI's own
//! application menus have too, stay in [`crate::menu`].

pub use gpui_kit::component::{ActiveTheme, Selectable, StyledExt, h_flex, v_flex};
pub use gpui_kit::prelude::FluentBuilder;
pub use neo_look::TypeScale;

pub use crate::icon::{Icon, IconName};
pub use crate::menu::{ContextMenuExt, DropdownMenu, PointMenu};
pub use crate::scroll::{SmoothScrollExt, SmoothUniformListExt};
pub use crate::{
    Button, Checkbox, CheckboxState, Choice, ClearFiltersButton, CollapsibleSection, ColourPicker,
    Confirm, CopyButton, Dialog, DialogFooter, EmptyState, ErrorState, Field, FieldSet, HoverRow,
    InlineErrorAlert, Input, PageTab, PageTabs, PageTabsVariant, Popover, Progress, Question,
    RowSurface, SaveBar, SearchField, Segmented, Skeleton, SkeletonGroup, Spinner, StateVariant,
    Switch, Tag, Textarea, Toast, ToastKind, Tooltip, field, field_grid, field_set, fields,
    floating, inset, separator, tooltip,
};
