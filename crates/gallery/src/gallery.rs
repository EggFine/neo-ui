// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The gallery's window: the title bar, the sidebar of pages, and the page.
//!
//! The samples' own state lives here too, in the fields their code names
//! (`self.clicks`, `self.volume`…): a sample reads as it would in any view.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::ElementExt as _;
use gpui_kit::base::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{Hex, Look, Mode, SLOW, standard_colours};
use neo_ui::chrome::{Titlebar, TitlebarHistory};
use neo_ui::markdown::MarkdownState;
use neo_ui::settings::nav_row;
use neo_ui::split::{SplitAxis, SplitEvent, SplitPane, SplitState};
use neo_ui::{
    AlphaPicked, ColourPicked, ColourPicker, ColourSource, MotionDirection, MotionStage, PointMenu,
    RevealOrigin, SelectOption, SidebarFold, SmoothScroll, SmoothScrollExt as _, ThemeReveal,
    Tooltip, primary_shortcut, reveal_should_run,
};
use neo_ui::{ThumbnailAxis, ThumbnailEvent, ThumbnailList};

use crate::nav::{GROUPS, Page, group_title};
use crate::pages::grid::Ledger;
use crate::pages::office::Deck;
use crate::search::Search;
use crate::{app_icon, pages, ui_text};

actions!(neo_gallery, [FocusSearch]);

const KEY_CONTEXT: &str = "NeoGallery";
/// The keys that find a page, as the search box and its tooltip name them.
pub(crate) const SEARCH_KEYS: &str = "Ctrl+K";

pub fn bind_keys(cx: &mut App) {
    let binding = primary_shortcut("cmd-k", "ctrl-k", FocusSearch, Some(KEY_CONTEXT), cx);
    cx.bind_keys([binding]);
}

/// How wide the sidebar is, open and folded to a rail of icons.
const SIDEBAR_WIDTH: Rems = Rems(15.5);
const RAIL_WIDTH: Rems = Rems(3.5);
/// How wide a page's column grows at most.
const PAGE_WIDTH: Rems = Rems(56.);
/// A window narrower than this folds the sidebar to its rail, so that the
/// page keeps most of the width.
const NARROW: Rems = Rems(60.);

pub struct Gallery {
    pub(crate) page: Page,
    back: Vec<Page>,
    forward: Vec<Page>,
    pub(crate) sidebar_folded: bool,
    /// Whether the window was narrow at the last frame, and whether the
    /// sidebar was folded before it got narrow: a wide window again leaves it
    /// as it was.
    narrow: bool,
    folded_wide: bool,
    fold: SidebarFold,
    reveal: ThemeReveal,
    /// The title bar's search box, the gallery's one search.
    pub(crate) search: Search,
    nav_scroll: SmoothScroll,
    /// Whether the sidebar has yet to bring the current page's row into
    /// view (when the gallery opens on a page, and when the page changes),
    /// and where that row was drawn last.
    reveal_nav: bool,
    nav_row_at: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// How wide the page's column was drawn last, its margins included.
    page_width: Rc<Cell<Option<Pixels>>>,
    page_scroll: SmoothScroll,
    pub(crate) focus: FocusHandle,

    // The samples' state, by the names their code uses.
    pub(crate) clicks: usize,
    pub(crate) wifi: bool,
    pub(crate) airplane: bool,
    pub(crate) plugins: [bool; 2],
    pub(crate) chores: [bool; 3],
    pub(crate) agree: bool,
    pub(crate) view: usize,
    pub(crate) align: usize,
    pub(crate) density: usize,
    pub(crate) interpreter: usize,
    pub(crate) pick_mode: usize,
    pub(crate) pick_pane: usize,
    pub(crate) pick_color: usize,
    pub(crate) recent: usize,
    pub(crate) volume: f32,
    pub(crate) brightness: f32,
    pub(crate) zoom: f32,
    pub(crate) slide_zoom: f32,
    pub(crate) slide_zoom_slider: bool,
    pub(crate) picker: Entity<ColourPicker>,
    pub(crate) picked: Hex,
    pub(crate) name: Entity<InputState>,
    pub(crate) password: Entity<InputState>,
    pub(crate) site: Entity<InputState>,
    pub(crate) notes: Entity<TextareaState>,
    pub(crate) query: Entity<InputState>,
    pub(crate) searching: bool,
    pub(crate) fruits: Rc<[SelectOption<SharedString>]>,
    pub(crate) fruit: SharedString,
    pub(crate) sorts: Rc<[SelectOption<SharedString>]>,
    pub(crate) sort: SharedString,
    pub(crate) weekdays: Rc<[SelectOption<usize>]>,
    pub(crate) weekday: Option<usize>,
    pub(crate) fonts: Rc<[SelectOption<SharedString>]>,
    pub(crate) font: SharedString,
    pub(crate) font_sizes: Rc<[SharedString]>,
    pub(crate) font_size: SharedString,
    pub(crate) range_names: Rc<[SharedString]>,
    pub(crate) cell_name: SharedString,
    pub(crate) tab: usize,
    pub(crate) inner_tab: usize,
    pub(crate) menu_said: SharedString,
    pub(crate) menu_sort: usize,
    pub(crate) menu_view: usize,
    pub(crate) point_menu: Option<PointMenu>,
    pub(crate) point_said: SharedString,
    pub(crate) popover_hidden: bool,
    pub(crate) popover_sizes: bool,
    pub(crate) popover_open: bool,
    pub(crate) progress: f32,
    pub(crate) retrying: bool,
    pub(crate) dirty: bool,
    pub(crate) saving: bool,
    pub(crate) just_saved: bool,
    pub(crate) deleted: bool,
    pub(crate) close_answer: Option<&'static str>,
    pub(crate) advanced_open: bool,
    pub(crate) card: usize,
    pub(crate) warm: bool,
    pub(crate) demo_fold: SidebarFold,
    pub(crate) demo_folded: bool,
    pub(crate) ribbon_tab: SharedString,
    pub(crate) ribbon_folded: bool,
    pub(crate) ribbon_in_table: bool,
    pub(crate) ribbon_said: SharedString,
    pub(crate) ribbon_style: SharedString,
    pub(crate) ribbon_transition: SharedString,
    pub(crate) backstage_open: bool,
    pub(crate) backstage_page: SharedString,
    pub(crate) backstage_focus: FocusHandle,
    pub(crate) see_through: Entity<ColourPicker>,
    pub(crate) see_through_alpha: f32,
    pub(crate) swatch: Option<Hex>,
    pub(crate) fill: Option<Hex>,
    pub(crate) fill_from: Option<ColourSource>,
    pub(crate) fill_recent: Vec<Hex>,
    pub(crate) fill_open: bool,
    pub(crate) sheets: Vec<(u64, SharedString, Option<Hex>)>,
    pub(crate) sheet_active: u64,
    pub(crate) sheet_renaming: Option<u64>,
    pub(crate) sheets_made: u64,
    pub(crate) many_active: u64,
    pub(crate) deck: Entity<ThumbnailList<Deck>>,
    pub(crate) strip: Entity<ThumbnailList<Deck>>,
    pub(crate) ledger: Entity<neo_ui::grid::DataGrid<Ledger>>,
    pub(crate) ledger_bar_expanded: bool,
    pub(crate) board: Entity<neo_ui::grid::DataGrid<pages::grid_board::Board>>,
    pub(crate) workspace: Entity<SplitState>,
    pub(crate) editor_notes: Entity<SplitState>,

    pub(crate) undone: usize,
    pub(crate) album: SharedString,
    pub(crate) album_name: Entity<InputState>,
    pub(crate) share_to: Entity<InputState>,
    pub(crate) share_note: Entity<InputState>,
    pub(crate) shared_with: SharedString,
    pub(crate) answer: SharedString,
    pub(crate) rows_loading: bool,
    pub(crate) reply: Entity<MarkdownState>,
    pub(crate) replying: bool,
    pub(crate) chat_reply: Entity<MarkdownState>,
    pub(crate) chat_replying: bool,
    pub(crate) chat_undone: bool,
    pub(crate) tool_running: bool,
    pub(crate) approval: Option<neo_ui::chat::ApprovalChoice>,
    pub(crate) approval_round: u64,
    pub(crate) chat_log: Entity<pages::chat_list::ChatLog>,
    pub(crate) chat_list: Entity<neo_ui::chat::ChatListState>,
    pub(crate) prompt_demo: pages::prompt::PromptDemo,
    pub(crate) ai_sidebar: pages::ai_sidebar::SidebarDemo,

    _subscriptions: Vec<Subscription>,
}

impl Gallery {
    pub fn new(page: Page, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(ui_text!("nav.search")));
        // The window's keys (Ctrl+K above all) are the gallery's from the
        // start, and again whenever the focus is lost, as when a page is
        // opened from the search: they reach it only with the focus inside it.
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let picked = Hex::new(0x3d, 0xd5, 0xff);
        let picker = cx.new(|cx| ColourPicker::new(picked, window, cx));
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("你的名字"));
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .default_value("hunter2")
        });
        let site = cx.new(|cx| InputState::new(window, cx).default_value("neo-ui.dev"));
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder("写点什么…")
        });
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("搜索组件"));

        let see_through = cx.new(|cx| ColourPicker::new(picked, window, cx).with_alpha(0.6));
        let mut subscriptions = vec![
            cx.subscribe_in(&search, window, |this, _, event: &InputEvent, _, cx| {
                this.heard_search(event, cx);
            }),
            cx.subscribe(&picker, |this, _, ColourPicked(hex): &ColourPicked, cx| {
                this.picked = *hex;
                cx.notify();
            }),
            cx.on_focus_lost(window, |this, window, cx| this.focus.focus(window, cx)),
        ];

        subscriptions.push(cx.subscribe(
            &see_through,
            |this, _, AlphaPicked(alpha): &AlphaPicked, cx| {
                this.see_through_alpha = *alpha;
                cx.notify();
            },
        ));
        subscriptions.push(cx.observe(&see_through, |_, _, cx| cx.notify()));
        let (chat_log, chat_list) = pages::chat_list::new_chat_log(cx);
        let deck = cx.new(|cx| ThumbnailList::new(Deck::new(), window, cx));
        let strip = cx
            .new(|cx| ThumbnailList::new(Deck::new(), window, cx).axis(ThumbnailAxis::Horizontal));
        for list in [&deck, &strip] {
            // A presentation opens on a slide: the second, here.
            list.update(cx, |list, cx| list.set_selection([2], Some(2), cx));
            subscriptions.push(cx.subscribe(list, |_, list, event: &ThumbnailEvent, cx| {
                list.update(cx, |list, cx| Deck::heard(list, event, cx));
                cx.notify();
            }));
        }
        let ledger = cx.new(|cx| {
            let mut grid =
                neo_ui::grid::DataGrid::new(Ledger::new(), window, cx).accessibility_label("预算");
            Ledger::shape(&mut grid, cx);
            grid
        });
        subscriptions.push(
            cx.subscribe_in(&ledger, window, |_, grid, event, window, cx| {
                // A filter button answers with a word, as its menu would open.
                if let neo_ui::grid::GridEvent::CellButtonPressed { cell, .. } = event {
                    let column = grid.read(cx).delegate().column_name(*cell);
                    neo_ui::Toast::info(ui_text!("sample.grid_sheet.filter", column = column))
                        .show(window, cx);
                }
                grid.update(cx, |grid, cx| Ledger::heard(grid, event, cx));
                cx.notify();
            }),
        );
        // A sheet with a chart and a picture over its cells; what is picked
        // shows under it.
        let board = cx.new(|cx| {
            let mut grid = neo_ui::grid::DataGrid::new(pages::grid_board::Board::new(), window, cx)
                .accessibility_label(ui_text!("sample.grid_floats.sales"));
            pages::grid_board::Board::shape(&mut grid, cx);
            grid
        });
        subscriptions.push(cx.observe(&board, |_, _, cx| cx.notify()));
        // A presentation's window: the outline, the slide over its notes,
        // and the properties.
        let workspace = cx.new(|_| {
            SplitState::new(SplitAxis::Horizontal)
                .pane(
                    SplitPane::new()
                        .size(px(200.))
                        .min(px(140.))
                        .max(px(320.))
                        .collapsible(true),
                )
                .pane(SplitPane::new().min(px(240.)).grows())
                .pane(
                    SplitPane::new()
                        .size(px(220.))
                        .min(px(160.))
                        .max(px(360.))
                        .collapsible(true),
                )
        });
        let editor_notes = cx.new(|_| {
            SplitState::new(SplitAxis::Vertical)
                .pane(SplitPane::new().min(px(120.)).grows())
                .pane(
                    SplitPane::new()
                        .size(px(110.))
                        .min(px(64.))
                        .collapsible(true),
                )
        });
        for split in [&workspace, &editor_notes] {
            subscriptions.push(cx.subscribe(split, |_, _, _: &SplitEvent, cx| cx.notify()));
        }
        let (prompt_demo, prompt_subscriptions) = pages::prompt::PromptDemo::new(window, cx);
        subscriptions.extend(prompt_subscriptions);
        let (ai_sidebar, sidebar_subscriptions) = pages::ai_sidebar::SidebarDemo::new(window, cx);
        subscriptions.extend(sidebar_subscriptions);

        Self {
            page,
            back: Vec::new(),
            forward: Vec::new(),
            sidebar_folded: false,
            narrow: false,
            folded_wide: false,
            fold: SidebarFold::new(SIDEBAR_WIDTH, RAIL_WIDTH),
            reveal: ThemeReveal::new(),
            search: Search::new(search),
            nav_scroll: SmoothScroll::new(),
            reveal_nav: true,
            nav_row_at: Rc::default(),
            page_width: Rc::default(),
            page_scroll: SmoothScroll::new(),
            focus,
            clicks: 0,
            wifi: true,
            airplane: false,
            plugins: [true, false],
            chores: [true, false, false],
            agree: false,
            view: 0,
            align: 1,
            density: 1,
            interpreter: 1,
            pick_mode: 0,
            pick_pane: 0,
            pick_color: 2,
            recent: 0,
            volume: 40.,
            brightness: 50.,
            zoom: 100.,
            slide_zoom: 66.,
            slide_zoom_slider: true,
            picker,
            picked,
            name,
            password,
            site,
            notes,
            query,
            searching: false,
            fruits: options(["苹果", "香蕉", "樱桃"]),
            fruit: "苹果".into(),
            sorts: options(["最新", "最热", "名称"]),
            sort: "最热".into(),
            weekdays: ["周一", "周二", "周三", "周四", "周五", "周六", "周日"]
                .into_iter()
                .enumerate()
                .map(|(day, name)| {
                    let english = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][day];
                    // Typed by its English name too: "t" for Tuesday.
                    let option =
                        SelectOption::new(day, format!("{english} {name}")).disabled(day == 6);
                    if day >= 5 {
                        option.hint("休息日")
                    } else {
                        option
                    }
                })
                .collect(),
            weekday: Some(0),
            fonts: [
                "Arial",
                "Calibri",
                "Georgia",
                "Times New Roman",
                "宋体",
                "黑体",
                "楷体",
            ]
            .into_iter()
            .map(|font| {
                let name = SharedString::from(font);
                let face = name.clone();
                // The Chinese fonts are found by their English names too.
                let aliases: &[&str] = match font {
                    "宋体" => &["SimSun", "Songti"],
                    "黑体" => &["SimHei", "Heiti"],
                    "楷体" => &["KaiTi", "Kaiti"],
                    _ => &[],
                };
                SelectOption::new(name.clone(), name.clone())
                    .search_aliases(aliases.iter().copied())
                    .preview(move |_, _| div().font_family(face.clone()).child(face.clone()))
            })
            .collect(),
            font: "宋体".into(),
            font_sizes: [
                "初号", "小初", "一号", "小一", "二号", "8", "9", "10", "10.5", "11", "12", "14",
                "16", "18", "20", "24", "28", "36", "48", "72",
            ]
            .into_iter()
            .map(SharedString::from)
            .collect(),
            font_size: "12".into(),
            range_names: ["A1", "B2:D7", "Sales", "Sales2026", "Table1"]
                .into_iter()
                .map(SharedString::from)
                .collect(),
            cell_name: "A1".into(),
            tab: 0,
            inner_tab: 0,
            menu_said: "—".into(),
            menu_sort: 0,
            menu_view: 0,
            point_menu: None,
            point_said: "—".into(),
            popover_hidden: false,
            popover_sizes: true,
            popover_open: false,
            progress: 0.4,
            retrying: false,
            dirty: true,
            saving: false,
            just_saved: false,
            deleted: false,
            close_answer: None,
            advanced_open: false,
            card: 0,
            warm: false,
            demo_fold: SidebarFold::new(rems(9.), rems(2.75)),
            demo_folded: false,
            ribbon_tab: "home".into(),
            ribbon_folded: false,
            ribbon_in_table: false,
            ribbon_said: SharedString::default(),
            ribbon_style: "正文".into(),
            ribbon_transition: "覆盖".into(),
            backstage_open: true,
            backstage_page: "open".into(),
            backstage_focus: cx.focus_handle(),
            see_through,
            see_through_alpha: 0.6,
            swatch: Some(standard_colours()[5]),
            fill: None,
            fill_from: None,
            fill_recent: Vec::new(),
            fill_open: false,
            sheets: vec![
                (1, "一月".into(), Some(standard_colours()[5])),
                (2, "二月".into(), None),
                (3, "三月".into(), Some(standard_colours()[7])),
                (4, "汇总".into(), None),
            ],
            sheet_active: 1,
            sheet_renaming: None,
            sheets_made: 4,
            many_active: 18,
            deck,
            strip,
            ledger,
            ledger_bar_expanded: false,
            board,
            workspace,
            editor_notes,

            undone: 0,
            album: "春游".into(),
            album_name: cx.new(|cx| InputState::new(window, cx).default_value("春游")),
            share_to: cx.new(|cx| InputState::new(window, cx).placeholder("名字或邮箱")),
            share_note: cx.new(|cx| InputState::new(window, cx)),
            shared_with: SharedString::default(),
            answer: SharedString::default(),
            rows_loading: true,
            reply: pages::markdown::new_reply(cx),
            replying: false,
            chat_reply: pages::chat::new_reply(cx),
            chat_replying: false,
            chat_undone: false,
            tool_running: false,
            approval: None,
            approval_round: 0,
            chat_log,
            chat_list,
            prompt_demo,
            ai_sidebar,

            _subscriptions: subscriptions,
        }
    }

    pub(crate) fn open(&mut self, page: Page, cx: &mut Context<Self>) {
        if page == self.page {
            return;
        }
        self.back.push(self.page);
        self.forward.clear();
        self.show(page, cx);
    }

    fn go_back(&mut self, cx: &mut Context<Self>) {
        if let Some(page) = self.back.pop() {
            self.forward.push(self.page);
            self.show(page, cx);
        }
    }

    fn go_forward(&mut self, cx: &mut Context<Self>) {
        if let Some(page) = self.forward.pop() {
            self.back.push(self.page);
            self.show(page, cx);
        }
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.page_scroll = SmoothScroll::new();
        self.reveal_nav = true;
        self.nav_row_at.set(None);
        cx.notify();
    }

    /// Brings the current page's row into the middle of the sidebar if it
    /// is not wholly in view, once it has been drawn: opened straight on a
    /// page low in the list, or moved to one by the search, the sidebar
    /// shows where the gallery is.
    fn reveal_current_row(&mut self, window: &mut Window) {
        if !self.reveal_nav {
            return;
        }
        let view = self.nav_scroll.handle().bounds();
        let Some(row) = self.nav_row_at.get().filter(|_| view.size.height > px(0.)) else {
            // Not drawn yet: look again on the next frame.
            window.request_animation_frame();
            return;
        };
        self.reveal_nav = false;
        if row.top() >= view.top() && row.bottom() <= view.bottom() {
            return;
        }
        let offset = self.nav_scroll.offset();
        let most = self.nav_scroll.max_offset().y;
        let y = (offset.y + view.center().y - row.center().y)
            .min(px(0.))
            .max(-most);
        self.nav_scroll.set_offset(point(offset.x, y));
    }

    /// Runs `then` on the gallery after `delay`: for the samples that show a
    /// moment of work (saving, retrying).
    pub(crate) fn after(
        &mut self,
        delay: Duration,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |this, cx| {
                then(this, cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Puts on `look`, opening it over the old one in a circle from `origin`
    /// when the change is one of theme (see `reveal_should_run`). The Motion
    /// page shows this code.
    pub(crate) fn change_look(
        &mut self,
        look: Look,
        origin: RevealOrigin,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        include!("snippets/change_look.rs")
    }

    /// Light or dark, the other way, from `origin`.
    pub(crate) fn flip_mode(
        &mut self,
        origin: RevealOrigin,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let look = neo_look::chosen(cx);
        let mode = if look.mode().is_dark() {
            Mode::Light
        } else {
            Mode::Dark
        };
        self.change_look(look.with_mode(mode), origin, window, cx);
    }

    fn switch_locale(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = if neo_i18n::is_zh() { "en" } else { "zh-CN" };
        self.set_locale(next, window, cx);
    }

    pub(crate) fn set_locale(&mut self, locale: &str, window: &mut Window, cx: &mut Context<Self>) {
        neo_i18n::set_locale(locale);
        self.search.field.update(cx, |state, cx| {
            state.set_placeholder(ui_text!("nav.search"), window, cx)
        });
        cx.refresh_windows();
    }

    /// Folds the sidebar to its rail once the window is narrower than
    /// [`NARROW`], and opens it again, if it was open, once the window is
    /// wide again. In between, its fold button works as ever.
    fn fold_when_narrow(&mut self, window: &Window) {
        let narrow = window.viewport_size().width < NARROW.to_pixels(window.rem_size());
        if narrow == self.narrow {
            return;
        }
        self.narrow = narrow;
        if narrow {
            self.folded_wide = self.sidebar_folded;
            self.sidebar_folded = true;
        } else {
            self.sidebar_folded = self.folded_wide;
        }
    }

    fn render_title_bar(&self, window: &mut Window, cx: &mut Context<Self>) -> Titlebar {
        let fold = cx.weak_entity();
        let back = cx.weak_entity();
        let forward = cx.weak_entity();
        let flip = cx.weak_entity();
        Titlebar::new(
            ui_text!("app.name"),
            img(app_icon()).size(rems(1.5)).flex_shrink_0(),
        )
        // The gallery's one search, which takes the typing itself.
        .center(self.render_search(window, cx))
        .sidebar_folded(self.sidebar_folded)
        .history(TitlebarHistory::new(
            !self.back.is_empty(),
            !self.forward.is_empty(),
        ))
        .push_right(
            neo_ui::Button::new("gallery-locale")
                .ghost()
                .small()
                .icon(Lucide::Languages)
                .tooltip(ui_text!("ui.switch_language"))
                .on_click(cx.listener(|this, _, window, cx| this.switch_locale(window, cx))),
        )
        .on_toggle_sidebar(move |_, cx| {
            let _ = fold.update(cx, |this, cx| {
                this.sidebar_folded = !this.sidebar_folded;
                cx.notify();
            });
        })
        .on_back(move |_, cx| {
            let _ = back.update(cx, |this, cx| this.go_back(cx));
        })
        .on_forward(move |_, cx| {
            let _ = forward.update(cx, |this, cx| this.go_forward(cx));
        })
        .on_toggle_dark(move |origin: &RevealOrigin, window, cx| {
            let _ = flip.update(cx, |this, cx| this.flip_mode(*origin, window, cx));
        })
    }

    fn render_nav_row(
        &self,
        page: Page,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = page == self.page;
        let theme = cx.theme();
        let (primary, muted) = (theme.primary, theme.muted_foreground);
        nav_row(
            ElementId::Name(format!("gallery-nav-{}", page.id()).into()),
            active,
            window,
            cx,
        )
        .h(rems(2.125))
        .gap(rems(0.625))
        .px(rems(0.5625))
        .child(
            Icon::new(page.icon())
                .size(rems(1.0625))
                .text_color(if active { primary } else { muted }),
        )
        .child(div().flex_1().min_w_0().truncate().child(page.title()))
        .when(active, |row| self.where_drawn(row))
        .on_click(cx.listener(move |this, _, _, cx| this.open(page, cx)))
    }

    /// `row`, the current page's, saying where it is drawn.
    fn where_drawn(&self, row: Stateful<Div>) -> Stateful<Div> {
        let at = self.nav_row_at.clone();
        row.on_prepaint(move |bounds, _, _| at.set(Some(bounds)))
    }

    fn render_rail_row(
        &self,
        page: Page,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let active = page == self.page;
        let theme = cx.theme();
        let (primary, muted) = (theme.primary, theme.muted_foreground);
        let title = page.title();
        nav_row(
            ElementId::Name(format!("gallery-rail-{}", page.id()).into()),
            active,
            window,
            cx,
        )
        .h(rems(2.125))
        .justify_center()
        .child(
            Icon::new(page.icon())
                .size(rems(1.0625))
                .text_color(if active { primary } else { muted }),
        )
        .tooltip(move |window, cx| Tooltip::new(title.clone()).build(window, cx))
        .when(active, |row| self.where_drawn(row))
        .on_click(cx.listener(move |this, _, _, cx| this.open(page, cx)))
    }

    /// The sidebar folded to a rail: one icon a page, the groups apart.
    fn render_rail(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut body = v_flex().gap(px(1.)).pb_3();
        for (ix, group) in GROUPS.iter().enumerate() {
            if ix > 0 {
                body = body.child(div().my_2().mx_2().h(px(1.)).bg(cx.theme().sidebar_border));
            }
            for page in group.pages {
                body = body.child(self.render_rail_row(*page, window, cx));
            }
        }
        v_flex().size_full().px_2().pt_1().child(
            div()
                .id("gallery-rail-scroll")
                .flex_1()
                .min_h_0()
                .smooth_y_scrollbar_with(&self.nav_scroll)
                .child(body),
        )
    }

    fn render_sidebar(
        &self,
        text_opacity: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let theme = cx.theme();
        let (muted, sidebar_fg) = (theme.muted_foreground, theme.sidebar_foreground);
        // Every page under its group: the search in the title bar lists what
        // it finds on its own, and leaves the sidebar as it is.
        let mut body = v_flex().gap(px(1.)).pb_3();
        for group in GROUPS {
            body = body.child(
                div()
                    .pt_3()
                    .pb_1()
                    .px(rems(0.5625))
                    .text_xs()
                    .font_medium()
                    .text_color(muted)
                    .child(group_title(group)),
            );
            for page in group.pages {
                body = body.child(self.render_nav_row(*page, window, cx));
            }
        }

        v_flex()
            .w(SIDEBAR_WIDTH)
            .h_full()
            .flex_shrink_0()
            .px_2()
            .pt_1()
            .opacity(text_opacity)
            .text_color(sidebar_fg)
            .child(
                div()
                    .id("gallery-nav-scroll")
                    .flex_1()
                    .min_h_0()
                    .smooth_y_scrollbar_with(&self.nav_scroll)
                    .child(body),
            )
    }

    /// How wide the page's content is, inside its margins, as it was drawn
    /// last: for a page that lays itself out by its width.
    pub(crate) fn page_content_width(&self, window: &Window) -> Option<Pixels> {
        let margins = window.rem_size() * 4.;
        self.page_width
            .get()
            .map(|width| (width - margins).max(px(0.)))
    }

    fn render_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let page = self.page;
        let (measured, gallery) = (self.page_width.clone(), cx.entity_id());
        let order = Page::all().position(|each| each == page).unwrap_or(0) as isize;
        let body = pages::render(self, page, window, cx);
        let theme = cx.theme();
        let header = v_flex()
            .gap_2()
            .child(
                div()
                    .text_2xl()
                    .font_semibold()
                    .text_color(theme.foreground)
                    .child(page.title()),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(page.summary()),
            )
            .when_some(page.import(), |d, import| {
                d.child(div().pt_2().child(crate::code::code_block(
                    &format!("gallery-import-{}", page.id()),
                    import,
                    cx,
                )))
            });

        div()
            .id(ElementId::Name(
                format!("gallery-page-{}", page.id()).into(),
            ))
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(theme.background)
            .rounded_tl(neo_look::radius_xl(cx))
            .border_t_1()
            .border_l_1()
            .border_color(theme.border)
            .smooth_y_scrollbar_with(&self.page_scroll)
            .child(
                // A new page settles in from below when it is further down the
                // sidebar, from above when further up.
                MotionStage::new("gallery-page-stage", page.id())
                    .direction(MotionDirection::Vertical)
                    .distance(px(10.))
                    .duration(SLOW)
                    .order(order)
                    .w_full()
                    .child(
                        h_flex().w_full().justify_center().child(
                            v_flex()
                                .w_full()
                                .max_w(PAGE_WIDTH)
                                .px_8()
                                .pt_7()
                                .pb_12()
                                .gap_8()
                                .child(header)
                                .child(body)
                                // A width that changed is the page's to lay
                                // out by on the next frame.
                                .on_prepaint(move |bounds, window, _| {
                                    let width = bounds.size.width;
                                    if measured.get() != Some(width) {
                                        measured.set(Some(width));
                                        window.on_next_frame(move |_, cx| cx.notify(gallery));
                                    }
                                }),
                        ),
                    ),
            )
            .into_any_element()
    }
}

impl Focusable for Gallery {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.reveal.finish_if_done(false, window);
        self.fold_when_narrow(window);
        self.reveal_current_row(window);
        let fold = self
            .fold
            .sync(self.sidebar_folded, Instant::now(), neo_look::motion(cx));
        if fold.is_animating() {
            window.request_animation_frame();
        }

        let title_bar = self.render_title_bar(window, cx);
        let sidebar = if fold.renders_open() {
            self.render_sidebar(fold.text_opacity(), window, cx)
        } else {
            self.render_rail(window, cx)
        };
        let page = self.render_page(window, cx);
        let theme = cx.theme();
        let base = self.reveal.old_background().unwrap_or(theme.sidebar);
        let body = v_flex()
            .size_full()
            .bg(theme.sidebar)
            .text_color(theme.foreground)
            .font_family(theme.font_family.clone())
            .child(title_bar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .items_stretch()
                    .child(
                        div()
                            .h_full()
                            .w(fold.width())
                            .flex_shrink_0()
                            .overflow_hidden()
                            .child(sidebar),
                    )
                    .child(page),
            );

        div()
            .id("neo-gallery")
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| {
                this.focus_search(window, cx);
            }))
            .relative()
            .size_full()
            .bg(base)
            .child(self.reveal.render(body, window))
    }
}

/// Options that stand for their own labels.
fn options<const N: usize>(labels: [&'static str; N]) -> Rc<[SelectOption<SharedString>]> {
    labels
        .into_iter()
        .map(|label| SelectOption::new(SharedString::from(label), label))
        .collect()
}

#[cfg(test)]
mod tests {
    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{AppContext as _, TestAppContext, WindowBounds, WindowOptions, px, size};
    use neo_look::{Look, Motion};

    use super::{Gallery, bind_keys};
    use crate::nav::Page;

    /// Opened straight on a page low in the list, the sidebar is scrolled
    /// to show its row; a page opened from far up the list brings its row
    /// into view again.
    #[gpui_kit::test]
    async fn the_sidebar_shows_the_current_pages_row(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
            bind_keys(cx);
        });
        let (window, gallery) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::new(
                            Default::default(),
                            size(px(1280.), px(560.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| cx.new(|cx| Gallery::new(Page::Grid, window, cx)),
                )
            })
            .await
            .expect("open the gallery");
        let draw = |cx: &mut TestAppContext| {
            for _ in 0..4 {
                cx.update_window(window, |_, window, cx| {
                    gpui_kit::base::test_support::begin_frame(window);
                    window.render_frame(cx);
                })
                .expect("window is open");
                cx.run_until_parked();
            }
        };
        let shown = |cx: &mut TestAppContext| {
            gallery.read_with(cx, |gallery, _| {
                let view = gallery.nav_scroll.handle().bounds();
                let row = gallery.nav_row_at.get().expect("the current row is drawn");
                (
                    row.top() >= view.top() && row.bottom() <= view.bottom(),
                    row,
                    view,
                )
            })
        };
        draw(cx);
        let (seen, row, view) = shown(cx);
        assert!(seen, "the grid's row {row:?} is in the sidebar {view:?}");
        assert!(
            gallery.read_with(cx, |gallery, _| gallery.nav_scroll.offset().y) < px(0.),
            "the sidebar scrolled down to it"
        );
        // Up at the top, then down to the last page again.
        gallery.update(cx, |gallery, cx| gallery.open(Page::Home, cx));
        draw(cx);
        assert!(shown(cx).0, "the home page's row");
        gallery.update(cx, |gallery, cx| gallery.open(Page::About, cx));
        draw(cx);
        assert!(shown(cx).0, "the last page's row");
    }

    /// A window narrower than [`super::NARROW`] folds the sidebar to its
    /// rail; a wide one again leaves it as the person left it.
    #[gpui_kit::test]
    async fn a_narrow_window_folds_the_sidebar_until_it_is_wide_again(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
            bind_keys(cx);
        });
        let (window, gallery) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds::new(
                            Default::default(),
                            size(px(1280.), px(840.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |window, cx| cx.new(|cx| Gallery::new(Page::Home, window, cx)),
                )
            })
            .await
            .expect("open the gallery");
        let resize = |width: f32, cx: &mut TestAppContext| {
            cx.simulate_window_resize(window, size(px(width), px(560.)));
            for _ in 0..3 {
                cx.update_window(window, |_, window, cx| {
                    gpui_kit::base::test_support::begin_frame(window);
                    window.render_frame(cx);
                })
                .expect("window is open");
                cx.run_until_parked();
            }
            gallery.read_with(cx, |gallery, _| gallery.sidebar_folded)
        };
        assert!(!resize(1280., cx), "a wide window shows the sidebar");
        assert!(resize(860., cx), "a narrow one folds it to a rail");
        assert!(!resize(1280., cx), "wide again, it opens again");

        // Folded by hand, it stays folded through a narrow window.
        gallery.update(cx, |gallery, cx| {
            gallery.sidebar_folded = true;
            cx.notify();
        });
        assert!(resize(860., cx));
        assert!(
            resize(1280., cx),
            "it was folded before the window got narrow"
        );
    }
}
