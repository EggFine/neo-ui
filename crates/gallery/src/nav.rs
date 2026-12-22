// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The gallery's pages and the groups the sidebar shows them in.

use gpui_kit::SharedString;
use gpui_kit::assets::IconName as Lucide;

use crate::ui_text;

/// One page of the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Home,
    Appearance,
    Tokens,
    Motion,
    Button,
    Toggles,
    Segmented,
    Slider,
    Zoom,
    Colour,
    Input,
    Search,
    Markdown,
    Chat,
    ChatList,
    Prompt,
    AiSidebar,
    Select,
    Combobox,
    Tabs,
    Menu,
    Tooltip,
    Popover,
    Progress,
    Tags,
    States,
    Saving,
    Form,
    Containers,
    Split,
    Headers,
    Ribbon,
    SheetTabs,
    Grid,
    Thumbnails,
    Metrics,
    About,

    Toast,
    Dialog,
    Spinner,
    Skeleton,
}

/// A run of pages under one heading in the sidebar.
pub struct Group {
    pub id: &'static str,
    pub pages: &'static [Page],
}

/// The sidebar, top to bottom.
pub const GROUPS: &[Group] = &[
    Group {
        id: "start",
        pages: &[Page::Home, Page::Appearance, Page::Tokens, Page::Motion],
    },
    Group {
        id: "input",
        pages: &[
            Page::Button,
            Page::Toggles,
            Page::Segmented,
            Page::Slider,
            Page::Zoom,
            Page::Colour,
        ],
    },
    Group {
        id: "text",
        pages: &[
            Page::Input,
            Page::Search,
            Page::Markdown,
            Page::Chat,
            Page::ChatList,
            Page::Prompt,
            Page::AiSidebar,
        ],
    },
    Group {
        id: "choose",
        pages: &[Page::Select, Page::Combobox, Page::Tabs],
    },
    Group {
        id: "overlay",
        pages: &[Page::Menu, Page::Tooltip, Page::Popover],
    },
    Group {
        id: "status",
        pages: &[Page::Progress, Page::Tags, Page::States, Page::Saving],
    },
    Group {
        id: "feedback",
        pages: &[Page::Toast, Page::Dialog, Page::Spinner, Page::Skeleton],
    },
    Group {
        id: "layout",
        pages: &[Page::Form, Page::Containers, Page::Split],
    },
    Group {
        id: "shell",
        pages: &[
            Page::Headers,
            Page::Ribbon,
            Page::SheetTabs,
            Page::Grid,
            Page::Thumbnails,
            Page::Metrics,
            Page::About,
        ],
    },
];

impl Page {
    /// Every page, in the sidebar's order.
    pub fn all() -> impl Iterator<Item = Page> {
        GROUPS.iter().flat_map(|group| group.pages.iter().copied())
    }

    /// The page's id: in element ids, dictionary keys and `--page=`.
    pub fn id(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::Appearance => "appearance",
            Page::Tokens => "tokens",
            Page::Motion => "motion",
            Page::Button => "button",
            Page::Toggles => "toggles",
            Page::Segmented => "segmented",
            Page::Slider => "slider",
            Page::Zoom => "zoom",
            Page::Colour => "colour",
            Page::Input => "input",
            Page::Search => "search",
            Page::Markdown => "markdown",
            Page::Chat => "chat",
            Page::ChatList => "chat_list",
            Page::Prompt => "prompt",
            Page::AiSidebar => "ai_sidebar",
            Page::Select => "select",
            Page::Combobox => "combobox",
            Page::Tabs => "tabs",
            Page::Menu => "menu",
            Page::Tooltip => "tooltip",
            Page::Popover => "popover",
            Page::Progress => "progress",
            Page::Tags => "tags",
            Page::States => "states",
            Page::Saving => "saving",
            Page::Form => "form",
            Page::Containers => "containers",
            Page::Split => "split",
            Page::Headers => "headers",
            Page::Ribbon => "ribbon",
            Page::SheetTabs => "sheet_tabs",
            Page::Grid => "grid",
            Page::Thumbnails => "thumbnails",
            Page::Metrics => "metrics",
            Page::About => "about",

            Page::Toast => "toast",
            Page::Dialog => "dialog",
            Page::Spinner => "spinner",
            Page::Skeleton => "skeleton",
        }
    }

    pub fn from_id(id: &str) -> Option<Page> {
        Page::all().find(|page| page.id() == id)
    }

    pub fn icon(self) -> Lucide {
        match self {
            Page::Home => Lucide::House,
            Page::Appearance => Lucide::Palette,
            Page::Tokens => Lucide::Braces,
            Page::Motion => Lucide::WandSparkles,
            Page::Button => Lucide::Zap,
            Page::Toggles => Lucide::SquareCheck,
            Page::Segmented => Lucide::Columns2,
            Page::Slider => Lucide::SlidersHorizontal,
            Page::Zoom => Lucide::ZoomIn,
            Page::Colour => Lucide::Sparkles,
            Page::Input => Lucide::Pencil,
            Page::Search => Lucide::Search,
            Page::Markdown => Lucide::FileText,
            Page::Chat => Lucide::MessagesSquare,
            Page::ChatList => Lucide::ScrollText,
            Page::Prompt => Lucide::SendHorizontal,
            Page::AiSidebar => Lucide::PanelRight,
            Page::Select => Lucide::ChevronsUpDown,
            Page::Combobox => Lucide::TextCursorInput,
            Page::Tabs => Lucide::LayoutDashboard,
            Page::Menu => Lucide::SquareMenu,
            Page::Tooltip => Lucide::MessageSquare,
            Page::Popover => Lucide::PanelTopOpen,
            Page::Progress => Lucide::Loader,
            Page::Tags => Lucide::Tag,
            Page::States => Lucide::CircleAlert,
            Page::Saving => Lucide::Save,
            Page::Form => Lucide::ListChecks,
            Page::Containers => Lucide::Boxes,
            Page::Split => Lucide::PanelsLeftBottom,
            Page::Headers => Lucide::LayoutGrid,
            Page::Ribbon => Lucide::PanelTop,
            Page::SheetTabs => Lucide::PanelBottom,
            Page::Grid => Lucide::Sheet,
            Page::Thumbnails => Lucide::GalleryVerticalEnd,
            Page::Metrics => Lucide::Activity,
            Page::About => Lucide::Info,

            Page::Toast => Lucide::Bell,
            Page::Dialog => Lucide::AppWindow,
            Page::Spinner => Lucide::LoaderCircle,
            Page::Skeleton => Lucide::SquareDashed,
        }
    }

    pub fn title(self) -> SharedString {
        ui_text!(&format!("page.{}.title", self.id()))
    }

    pub fn summary(self) -> SharedString {
        ui_text!(&format!("page.{}.summary", self.id()))
    }

    /// What a crate writes to use this page's pieces; none for the pages
    /// that are not about one piece.
    pub fn import(self) -> Option<&'static str> {
        Some(match self {
            Page::Home => return None,
            Page::Appearance => {
                "use neo_ui::settings::{Appearance, Picked, ThemeSketch};"
            }
            Page::About => {
                "use neo_ui::settings::{About, AboutLink, Contact, Copied};"
            }
            Page::Tokens => "use neo_look::{BODY, CAPTION, CONTROL, FAST, radius_lg};",
            Page::Motion => {
                "use neo_ui::{\n    MotionDirection, MotionStage, RevealOrigin, SidebarFold,\n    ThemeReveal, reveal_should_run, transition_color,\n};"
            }
            Page::Button => "use neo_ui::{Button, CopyButton, DropdownMenu as _, MenuItem};",
            Page::Toggles => "use neo_ui::{Checkbox, Switch};",
            Page::Segmented => "use neo_ui::{Choice, Segmented};",
            Page::Slider => "use neo_ui::Slider;",
            Page::Zoom => "use neo_ui::ZoomControl;",
            Page::Colour => {
                "use neo_ui::{\n    AlphaPicked, ColourMenu, ColourPicked, ColourPicker, ColourSource, ColourSwatches,\n    theme_shades,\n};"
            }
            Page::Input => {
                "use neo_ui::{Input, Textarea};\nuse gpui_kit::base::input::{InputState, TextareaState};"
            }
            Page::Search => "use neo_ui::SearchField;\nuse gpui_kit::base::input::InputState;",
            Page::Markdown => "use neo_ui::markdown::{Markdown, MarkdownState};",
            Page::Chat => {
                "use neo_ui::chat::{\n    ApprovalCard, ApprovalChoice, ChatAction, ChatAvatar, ChatMessage, ChatRole,\n    ToolCall, ToolCallStatus,\n};\nuse neo_ui::markdown::MarkdownState;"
            }
            Page::ChatList => {
                "use neo_ui::chat::{ChatAvatar, ChatList, ChatListState, ChatMessage, ChatRole};"
            }
            Page::Prompt => {
                "use neo_ui::chat::{\n    AttachmentStatus, PromptAttachment, PromptInput, PromptInputEvent, PromptInputState,\n    PromptSuggestion, PromptTrigger,\n};"
            }
            Page::AiSidebar => {
                "use neo_ui::chat::{\n    ApprovalCard, ChatAction, ChatList, ChatListState, ChatMessage, PromptInput,\n    PromptInputState, ToolCall, ToolCallStatus,\n};"
            }
            Page::Select => "use neo_ui::{Select, SelectOption, SelectSize};",
            Page::Combobox => "use neo_ui::{ComboBox, ComboFilter, SelectSize};",
            Page::Tabs => "use neo_ui::{PageTab, PageTabs, PageTabsVariant};",
            Page::Menu => {
                "use neo_ui::{\n    ContextMenuExt as _, DropdownMenu as _, Menu, MenuItem, PointMenu,\n    menu_picker, more_button,\n};"
            }
            Page::Tooltip => "use neo_ui::{Tooltip, tooltip};",
            Page::Popover => "use neo_ui::Popover;",
            Page::Progress => "use neo_ui::Progress;",
            Page::Tags => "use neo_ui::{Tag, kbd};",
            Page::States => {
                "use neo_ui::{ClearFiltersButton, EmptyState, ErrorState, InlineErrorAlert};"
            }
            Page::Saving => "use neo_ui::{Confirm, Question, SaveBar};",
            Page::Form => {
                "use neo_ui::settings::SettingRow;\nuse neo_ui::{field, field_set, fields};"
            }
            Page::Containers => {
                "use neo_ui::{\n    CollapsibleSection, HoverRow, RowSurface, floating, inset, separator,\n};"
            }
            Page::Split => {
                "use neo_ui::split::{Split, SplitAxis, SplitEvent, SplitPane, SplitState};"
            }
            Page::Headers => {
                "use neo_ui::chrome::{\n    Breadcrumb, EntityHeader, EntityIcon, HeroBanner, SectionHeader,\n    StatusIndicator,\n};"
            }
            Page::Ribbon => {
                "use neo_ui::ribbon::{\n    Ribbon, RibbonButton, RibbonGallery, RibbonGalleryItem, RibbonGroup,\n    RibbonSplitButton, RibbonTab, ribbon_row, ribbon_rows,\n};\nuse neo_ui::{DropdownMenu as _, Select, SelectSize};"
            }
            Page::SheetTabs => "use neo_ui::{SheetTab, SheetTabs};",
            Page::Grid => {
                "use neo_ui::grid::{\n    AxisSizes, CellLook, CellView, DataGrid, GridCell, GridDelegate,\n    GridEvent, GridRange,\n};"
            }
            Page::Thumbnails => {
                "use neo_ui::{\n    ThumbnailAxis, ThumbnailDelegate, ThumbnailEvent, ThumbnailList,\n};"
            }
            Page::Metrics => {
                "use neo_ui::chrome::{Kpi, KpiStrip, Sparkline, TaskRow, TaskStatus};"
            }

            Page::Toast => "use neo_ui::Toast;",
            Page::Dialog => "use neo_ui::{Dialog, DialogFooter};",
            Page::Spinner => "use neo_ui::Spinner;",
            Page::Skeleton => "use neo_ui::{Skeleton, SkeletonGroup};",
        })
    }

    /// Whether `query` names this page, in either language or by its id.
    pub fn matches(self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.id().contains(&query)
            || self.title().to_lowercase().contains(&query)
            || self.summary().to_lowercase().contains(&query)
    }
}

/// The heading over a group in the sidebar.
pub fn group_title(group: &Group) -> SharedString {
    ui_text!(&format!("nav.group.{}", group.id))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// The ids the sample files under `pages/samples/` give their samples.
    fn sample_ids() -> Vec<String> {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pages/samples");
        let mut ids: Vec<String> = std::fs::read_dir(folder)
            .expect("the samples folder")
            .filter_map(|entry| {
                let name = entry.ok()?.file_name().into_string().ok()?;
                name.strip_suffix(".rs").map(str::to_string)
            })
            .collect();
        ids.sort();
        ids
    }

    #[test]
    fn every_page_group_and_sample_has_words_in_both_languages() {
        // Asked of the table itself: `t!` would quietly fall back to English.
        let table = crate::_rust_i18n_backend();
        for locale in ["en", "zh-CN"] {
            let mut keys: Vec<String> = Vec::new();
            for page in Page::all() {
                keys.push(format!("page.{}.title", page.id()));
                keys.push(format!("page.{}.summary", page.id()));
            }
            for group in GROUPS {
                keys.push(format!("nav.group.{}", group.id));
            }
            for id in sample_ids() {
                keys.push(format!("sample.{id}.title"));
                keys.push(format!("sample.{id}.note"));
            }
            for key in keys {
                assert!(
                    table.translate(locale, &key).is_some(),
                    "no {locale} words for {key}"
                );
            }
        }
    }

    #[test]
    fn ids_are_unique_and_round_trip() {
        let mut seen = HashSet::new();
        for page in Page::all() {
            assert!(seen.insert(page.id()), "two pages are called {}", page.id());
            assert_eq!(Page::from_id(page.id()), Some(page));
        }
    }

    #[test]
    fn every_sample_file_is_shown_on_a_page() {
        let pages = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pages");
        let mut shown = String::new();
        for entry in std::fs::read_dir(pages)
            .expect("the pages folder")
            .flatten()
        {
            if entry.path().extension().is_some_and(|ext| ext == "rs") {
                shown.push_str(&std::fs::read_to_string(entry.path()).expect("a page"));
            }
        }
        for id in sample_ids() {
            assert!(
                shown.contains(&format!("include!(\"samples/{id}.rs\")")),
                "{id} is on no page"
            );
        }
    }
}
