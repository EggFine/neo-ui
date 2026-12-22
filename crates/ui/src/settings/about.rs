// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The open-editorial About page ([`About`]), with no outer bordered box
//! card and no tech-stack line. Everything product-specific (the website,
//! the contacts, the legal notices) comes from the host app:
//! 1. Hero: `48x48` squircle app icon + bold product name + `版本 X.Y.Z` +
//!    optional channel pill (`Beta` / `Canary`) + right-aligned website button
//! 2. Optional updates slot (so a host can inject its self-updater)
//! 3. `separator` -> **反馈**: the host's description and [`Contact`]s, each with
//!    copy + transient `已复制` feedback, plus `复制版本信息`, optional `导出诊断包`,
//!    optional `打开日志文件夹` / `打开数据目录`, optional `去反馈`
//! 4. `separator` -> **这台电脑** (`系统` + optional `数据目录`)
//! 5. `separator` -> **版权与声明**: the host's legal lines, link buttons and footnotes

use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, radius_xl};

use crate::copy::{CopyFlash, copy_and_flash};
use crate::{Button, Copied, Tag, field_set, separator};

/// A press of one of the page's buttons.
type Press = Rc<dyn Fn(&mut Window, &mut App)>;
/// Told of each copy.
type CopiedHandler = Rc<dyn Fn(&Copied, &mut Window, &mut App)>;
/// Wraps a named section (`"feedback"`, `"computer"`, `"legal"`).
type SectionWrapper = Rc<dyn Fn(&'static str, Div, &App) -> Div>;

/// The key the version info's copy is confirmed under, and reported as.
const VERSION_INFO: &str = "copy-version-info";

/// One way to reach the people behind the app (a chat group, a social account),
/// shown with a copy button on the About page and in the channel popover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contact {
    /// Id of the copy button, and what [`Copied::id`] says.
    pub(crate) id: SharedString,
    pub(crate) label: SharedString,
    pub(crate) value: SharedString,
    /// Tooltip of the copy button.
    pub(crate) copy_tip: SharedString,
}

impl Contact {
    /// A way to reach the people behind the app, `label` saying what it is
    /// (a chat group) and `value` what is copied (its number). The copy
    /// button's tooltip says "Copy", in the language chosen when this is
    /// made, until [`Self::copy_tip`] says more.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.into(),
            copy_tip: neo_i18n::text("common.actions.copy"),
        }
    }

    /// The copy button's tooltip, such as "Copy the group number".
    pub fn copy_tip(mut self, tip: impl Into<SharedString>) -> Self {
        self.copy_tip = tip.into();
        self
    }
}

/// A link button in the legal section (a license, terms of use…).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AboutLink {
    /// Element id of the button.
    pub(crate) id: SharedString,
    pub(crate) label: SharedString,
    pub(crate) url: SharedString,
}

impl AboutLink {
    /// A button called `label` that opens `url`.
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        url: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            url: url.into(),
        }
    }
}

/// Visual tone for the optional release channel pill (`Beta` / `Canary`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChannelStyle {
    #[default]
    Primary,
    Warning,
    Secondary,
}

/// App icon source rendered inside the `48x48` Hero squircle.
pub enum AboutIcon {
    Image(Arc<Image>),
    RenderImage(Arc<RenderImage>),
    Element(AnyElement),
}

impl AboutIcon {
    pub fn from_image(image: Arc<Image>) -> Self {
        Self::Image(image)
    }

    pub fn from_render_image(image: Arc<RenderImage>) -> Self {
        Self::RenderImage(image)
    }

    pub fn from_element(element: impl IntoElement) -> Self {
        Self::Element(element.into_any_element())
    }
}

impl From<Arc<Image>> for AboutIcon {
    fn from(image: Arc<Image>) -> Self {
        Self::Image(image)
    }
}

impl From<Arc<RenderImage>> for AboutIcon {
    fn from(image: Arc<RenderImage>) -> Self {
        Self::RenderImage(image)
    }
}

/// What the website button says when the app names nothing else: the site
/// it opens, without scheme, `www.` or path (`https://www.example.com/a`
/// reads `example.com`).
pub(crate) fn website_host(url: &str) -> SharedString {
    let bare = url.trim();
    let bare = bare.split_once("://").map_or(bare, |(_, rest)| rest);
    let bare = bare.strip_prefix("www.").unwrap_or(bare);
    let host = bare.split(['/', '?', '#']).next().unwrap_or(bare);
    SharedString::from(host.to_string())
}

/// A short description of this computer's system (`"Windows, x86_64"`), what
/// the About page shows until the app gives a fuller one.
pub fn os_summary() -> SharedString {
    let os = match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    };
    format!("{os}, {}", std::env::consts::ARCH).into()
}

/// The About page: the app's icon, name, version and website, the ways to
/// reach the people behind it, this computer, and the legal notices.
///
/// ```ignore
/// About::new(app_icon(), "Notes", env!("CARGO_PKG_VERSION"))
///     .website_url("https://example.com")
///     .contacts(vec![Contact::new("copy-chat", "Chat", "12345")])
///     .on_copied(|copied: &Copied, window, cx| ..)
/// ```
#[derive(IntoElement)]
pub struct About {
    icon: AboutIcon,
    name: SharedString,
    version: SharedString,
    channel_badge: Option<SharedString>,
    channel_style: ChannelStyle,
    website_url: SharedString,
    website_label: Option<SharedString>,
    os_summary: SharedString,
    data_dir_display: Option<SharedString>,
    version_report_override: Option<SharedString>,
    feedback_desc: Option<SharedString>,
    contacts: Vec<Contact>,
    legal_lines: Vec<SharedString>,
    legal_links: Vec<AboutLink>,
    legal_footnotes: Vec<SharedString>,
    updates_slot: Option<AnyElement>,
    on_export_diagnostics: Option<Press>,
    exporting_diagnostics: bool,
    on_open_logs: Option<Press>,
    on_open_data_dir: Option<Press>,
    feedback_url: Option<SharedString>,
    on_send_feedback: Option<Press>,
    on_copied: Option<CopiedHandler>,
    wrap_section: Option<SectionWrapper>,
    style: StyleRefinement,
}

impl About {
    /// The About page of the app called `name`, at `version`, with its icon
    /// (an [`Arc<Image>`], an [`Arc<RenderImage>`] or an [`AboutIcon`]).
    pub fn new(
        icon: impl Into<AboutIcon>,
        name: impl Into<SharedString>,
        version: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon: icon.into(),
            name: name.into(),
            version: version.into(),
            channel_badge: None,
            channel_style: ChannelStyle::Primary,
            website_url: SharedString::default(),
            website_label: None,
            os_summary: os_summary(),
            data_dir_display: None,
            version_report_override: None,
            feedback_desc: None,
            contacts: Vec::new(),
            legal_lines: Vec::new(),
            legal_links: Vec::new(),
            legal_footnotes: Vec::new(),
            updates_slot: None,
            on_export_diagnostics: None,
            exporting_diagnostics: false,
            on_open_logs: None,
            on_open_data_dir: None,
            feedback_url: None,
            on_send_feedback: None,
            on_copied: None,
            wrap_section: None,
            style: StyleRefinement::default(),
        }
    }

    /// The release channel (`Beta`, `Canary`) in a pill after the version.
    pub fn channel_badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.channel_badge = Some(badge.into());
        self
    }

    /// The tone of the channel pill ([`ChannelStyle::Primary`] until set).
    pub fn channel_style(mut self, style: ChannelStyle) -> Self {
        self.channel_style = style;
        self
    }

    /// The website the hero's button opens; no button until set.
    pub fn website_url(mut self, url: impl Into<SharedString>) -> Self {
        self.website_url = url.into();
        self
    }

    /// What the website button says instead of the site's host.
    pub fn website_label(mut self, label: impl Into<SharedString>) -> Self {
        self.website_label = Some(label.into());
        self
    }

    /// What the page says of this computer's system ([`os_summary`] until set).
    pub fn os_summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.os_summary = summary.into();
        self
    }

    /// The app's data folder, shown under the system.
    pub fn data_dir_display(mut self, path: impl Into<SharedString>) -> Self {
        self.data_dir_display = Some(path.into());
        self
    }

    /// What "Copy version info" copies, in place of [`Self::version_report`]'s
    /// own.
    pub fn version_report_override(mut self, report: impl Into<SharedString>) -> Self {
        self.version_report_override = Some(report.into());
        self
    }

    /// Formats the plain bug-report string copied by "Copy version info".
    pub fn version_report(&self) -> String {
        version_report(
            &self.name,
            &self.version,
            self.channel_badge.as_ref(),
            &self.os_summary,
            self.version_report_override.as_ref(),
        )
    }

    /// The line under the feedback title.
    pub fn feedback_desc(mut self, desc: impl Into<SharedString>) -> Self {
        self.feedback_desc = Some(desc.into());
        self
    }

    /// The ways to reach the people behind the app, each with a copy button.
    pub fn contacts(mut self, contacts: Vec<Contact>) -> Self {
        self.contacts = contacts;
        self
    }

    /// The legal section: `lines`, then a row of `links`, then `footnotes`.
    pub fn legal(
        mut self,
        lines: Vec<SharedString>,
        links: Vec<AboutLink>,
        footnotes: Vec<SharedString>,
    ) -> Self {
        self.legal_lines = lines;
        self.legal_links = links;
        self.legal_footnotes = footnotes;
        self
    }

    /// What stands under the hero, such as the app's own updater.
    pub fn updates_slot(mut self, slot: impl IntoElement) -> Self {
        self.updates_slot = Some(slot.into_any_element());
        self
    }

    /// Shows "Export diagnostics", which calls `f`.
    pub fn on_export_diagnostics(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_export_diagnostics = Some(Rc::new(f));
        self
    }

    /// Whether the diagnostics are being exported, which the button shows.
    pub fn exporting_diagnostics(mut self, exporting: bool) -> Self {
        self.exporting_diagnostics = exporting;
        self
    }

    /// Shows "Open logs folder", which calls `f`.
    pub fn on_open_logs(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open_logs = Some(Rc::new(f));
        self
    }

    /// Shows "Open data folder", which calls `f`.
    pub fn on_open_data_dir(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open_data_dir = Some(Rc::new(f));
        self
    }

    /// Shows "Send feedback", which opens `url` (unless
    /// [`Self::on_send_feedback`] is set).
    pub fn feedback_url(mut self, url: impl Into<SharedString>) -> Self {
        self.feedback_url = Some(url.into());
        self
    }

    /// Shows "Send feedback", which calls `f`.
    pub fn on_send_feedback(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_send_feedback = Some(Rc::new(f));
        self
    }

    /// Called after each copy, with the copy button's id (a contact's, or
    /// `"copy-version-info"`) and what it copied.
    pub fn on_copied(mut self, f: impl Fn(&Copied, &mut Window, &mut App) + 'static) -> Self {
        self.on_copied = Some(Rc::new(f));
        self
    }

    /// Wraps each named section (`"feedback"`, `"computer"`, `"legal"`), such
    /// as for a settings search's highlight ring.
    pub fn wrap_section(mut self, f: impl Fn(&'static str, Div, &App) -> Div + 'static) -> Self {
        self.wrap_section = Some(Rc::new(f));
        self
    }
}

impl Styled for About {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for About {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_section(window, cx)
    }
}

/// The plain bug-report string copied by "Copy version info".
fn version_report(
    name: &SharedString,
    version: &SharedString,
    channel_badge: Option<&SharedString>,
    os_summary: &SharedString,
    report_override: Option<&SharedString>,
) -> String {
    if let Some(custom) = report_override {
        return custom.to_string();
    }
    match channel_badge {
        Some(badge) if !badge.trim().is_empty() => {
            format!("{name} {version} ({badge})\n{os_summary}")
        }
        _ => format!("{name} {version}\n{os_summary}"),
    }
}

/// Copies `payload`, confirms it under `key` for a moment, and tells the
/// app's observer.
fn trigger_copy_flash(
    state: &Entity<CopyFlash<SharedString>>,
    key: &SharedString,
    payload: &SharedString,
    observer: Option<&CopiedHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    copy_and_flash(state, key.clone(), payload, window, cx);
    if let Some(cb) = observer {
        let copied = Copied {
            id: key.clone(),
            value: payload.clone(),
        };
        cb(&copied, window, cx);
    }
}

impl About {
    /// The page itself, as a [`Div`]: what the deprecated [`render_neo_about`]
    /// returned.
    fn into_section(self, window: &mut Window, cx: &mut App) -> Div {
        let copied_state = window.use_keyed_state("neo-about-copied-flash", cx, |_, _| {
            CopyFlash::<SharedString>::default()
        });
        let active_copied = copied_state.read(cx).key().cloned();

        let theme = cx.theme();
        let (quiet, strong, primary, mono_font) = (
            theme.muted_foreground,
            theme.foreground,
            theme.primary,
            theme.mono_font_family.clone(),
        );
        let line = || {
            div()
                .text_size(CAPTION)
                .line_height(relative(1.625))
                .text_color(quiet)
        };

        let version_report: SharedString = self.version_report().into();
        let website_url = self.website_url.clone();
        let website_said = self
            .website_label
            .clone()
            .unwrap_or_else(|| website_host(&website_url));
        let feedback_desc = self.feedback_desc.clone();
        let contacts_list = self.contacts.clone();
        let legal_lines = self.legal_lines.clone();
        let legal_link_list = self.legal_links.clone();
        let has_links = !legal_link_list.is_empty();
        let legal_footnotes = self.legal_footnotes.clone();

        let icon_radius = radius_xl(cx);
        let icon_el: AnyElement = match self.icon {
            AboutIcon::Image(image) => img(image)
                .size(px(48.))
                .flex_shrink_0()
                .rounded(icon_radius)
                .into_any_element(),
            AboutIcon::RenderImage(image) => img(image)
                .size(px(48.))
                .flex_shrink_0()
                .rounded(icon_radius)
                .into_any_element(),
            AboutIcon::Element(el) => div()
                .size(px(48.))
                .flex_shrink_0()
                .rounded(icon_radius)
                .overflow_hidden()
                .child(el)
                .into_any_element(),
        };

        let channel_pill = self.channel_badge.map(|badge| match self.channel_style {
            ChannelStyle::Primary => Tag::chip()
                .small()
                .bg(primary.opacity(0.15))
                .text_color(primary)
                .font_medium()
                .child(badge),
            ChannelStyle::Warning => Tag::warning().small().child(badge),
            ChannelStyle::Secondary => Tag::secondary().small().child(badge),
        });

        let hero = h_flex()
            .w_full()
            .items_center()
            .gap_4()
            .child(icon_el)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(rems(0.125))
                    .child(
                        div()
                            .text_size(rems(1.125))
                            .font_semibold()
                            .text_color(strong)
                            .child(self.name),
                    )
                    .child(
                        h_flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_size(BODY).text_color(quiet).child(
                                neo_i18n::text_with(
                                    "common.about.version",
                                    &[("version", self.version.as_ref())],
                                ),
                            ))
                            .children(channel_pill),
                    ),
            )
            .when(!website_url.is_empty(), |hero| {
                hero.child(
                    Button::new("neo-about-open-website")
                        .outline()
                        .small()
                        .icon(Lucide::ExternalLink)
                        .label(website_said)
                        .on_click(move |_, _, cx| cx.open_url(website_url.as_ref())),
                )
            });

        let places: Vec<_> = contacts_list
            .iter()
            .map(|c| {
                (
                    c.id.clone(),
                    c.label.clone(),
                    c.value.clone(),
                    c.copy_tip.clone(),
                )
            })
            .collect();
        let cell = || h_flex().h(rems(2.));
        let contacts = h_flex()
            .max_w(rems(26.))
            .items_start()
            .gap_3()
            .text_size(BODY)
            .child(
                v_flex()
                    .flex_shrink_0()
                    .gap_1()
                    .whitespace_nowrap()
                    .text_color(quiet)
                    .children(
                        places
                            .iter()
                            .map(|(_, label, ..)| cell().child(label.clone())),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .font_medium()
                    .text_color(strong)
                    .children(
                        places
                            .iter()
                            .map(|(_, _, value, _)| cell().child(value.clone())),
                    ),
            )
            .child(v_flex().flex_shrink_0().gap_1().children(places.iter().map(
                |(id, _, value, tip)| {
                    let (key, value) = (id.clone(), value.clone());
                    let is_copied = active_copied.as_ref() == Some(&key);
                    let flash_state = copied_state.clone();
                    let observer = self.on_copied.clone();
                    let btn = Button::new(key.clone())
                        .ghost()
                        .small()
                        .tooltip(if is_copied {
                            neo_i18n::text("common.about.copied")
                        } else {
                            tip.clone()
                        })
                        .on_click(move |_, window, cx| {
                            trigger_copy_flash(
                                &flash_state,
                                &key,
                                &value,
                                observer.as_ref(),
                                window,
                                cx,
                            );
                        });
                    if is_copied {
                        btn.icon(Icon::new(Lucide::Check).text_color(primary))
                            .label(neo_i18n::text("common.about.copied"))
                            .text_color(primary)
                    } else {
                        btn.icon(Lucide::Copy)
                    }
                },
            )));

        let version_copied = active_copied.as_deref() == Some(VERSION_INFO);
        let version_flash = copied_state.clone();
        let version_observer = self.on_copied.clone();
        let copy_version_btn = Button::new("neo-about-copy-version-info")
            .outline()
            .small()
            .icon(if version_copied {
                Icon::new(Lucide::Check).text_color(primary)
            } else {
                Icon::new(Lucide::Copy)
            })
            .label(if version_copied {
                neo_i18n::text("common.about.copied")
            } else {
                neo_i18n::text("common.about.copy_version_info")
            })
            .on_click(move |_, window, cx| {
                trigger_copy_flash(
                    &version_flash,
                    &SharedString::new_static(VERSION_INFO),
                    &version_report,
                    version_observer.as_ref(),
                    window,
                    cx,
                );
            });

        let export_btn = self.on_export_diagnostics.map(|cb| {
            Button::new("neo-about-export-diagnostics")
                .outline()
                .small()
                .icon(Lucide::FileArchive)
                .label(neo_i18n::text("common.about.export_diag"))
                .loading(self.exporting_diagnostics)
                .on_click(move |_, window, cx| cb(window, cx))
        });

        let open_logs_btn = self.on_open_logs.map(|cb| {
            Button::new("neo-about-open-logs")
                .outline()
                .small()
                .icon(Lucide::FolderOpen)
                .label(neo_i18n::text("common.about.open_logs"))
                .on_click(move |_, window, cx| cb(window, cx))
        });

        let open_data_btn = self.on_open_data_dir.map(|cb| {
            Button::new("neo-about-open-data-dir")
                .outline()
                .small()
                .icon(Lucide::FolderOpen)
                .label(neo_i18n::text("common.about.open_data_dir"))
                .on_click(move |_, window, cx| cb(window, cx))
        });

        let send_feedback_btn = match (self.on_send_feedback, self.feedback_url) {
            (Some(cb), _) => Some(
                Button::new("neo-about-send-feedback")
                    .outline()
                    .small()
                    .icon(Lucide::MessageSquareText)
                    .label(neo_i18n::text("common.about.send_feedback"))
                    .on_click(move |_, window, cx| cb(window, cx)),
            ),
            (None, Some(url)) => Some(
                Button::new("neo-about-send-feedback")
                    .outline()
                    .small()
                    .icon(Lucide::MessageSquareText)
                    .label(neo_i18n::text("common.about.send_feedback"))
                    .on_click(move |_, _, cx| cx.open_url(url.as_ref())),
            ),
            (None, None) => None,
        };

        let wrap = |section: &'static str, content: Div| -> Div {
            match &self.wrap_section {
                Some(wrapper) => wrapper(section, content, cx),
                None => content,
            }
        };

        let feedback_section = wrap(
            "feedback",
            div().child(
                field_set(neo_i18n::text("common.about.feedback_title"))
                    .when_some(feedback_desc, |set, desc| {
                        set.child(line().mt(rems(-0.25)).mb(rems(-0.375)).child(desc))
                    })
                    .when(!places.is_empty(), |set| set.child(contacts))
                    .child(
                        h_flex()
                            .flex_wrap()
                            .gap_2()
                            .child(copy_version_btn)
                            .children(export_btn)
                            .children(open_logs_btn)
                            .children(open_data_btn)
                            .children(send_feedback_btn),
                    ),
            ),
        );

        let computer_facts = v_flex()
            .w_full()
            .gap_2()
            .child(
                h_flex()
                    .items_start()
                    .gap_6()
                    .text_size(BODY)
                    .child(
                        div()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_color(quiet)
                            .child(neo_i18n::text("common.about.system")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(strong)
                            .child(self.os_summary),
                    ),
            )
            .when_some(self.data_dir_display, |col, data_dir| {
                col.child(
                    h_flex()
                        .items_start()
                        .gap_6()
                        .text_size(BODY)
                        .child(
                            div()
                                .flex_shrink_0()
                                .whitespace_nowrap()
                                .text_color(quiet)
                                .child(neo_i18n::text("common.about.data_dir")),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .font_family(mono_font)
                                .text_size(CAPTION)
                                .line_height(relative(1.5))
                                .truncate()
                                .text_color(strong)
                                .child(data_dir),
                        ),
                )
            });

        let computer_section = wrap(
            "computer",
            div().child(field_set(neo_i18n::text("common.about.this_pc")).child(computer_facts)),
        );

        let legal_links = h_flex()
            .flex_wrap()
            .gap_2()
            .children(legal_link_list.into_iter().map(|link| {
                let url = link.url;
                Button::new(link.id)
                    .outline()
                    .small()
                    .icon(Lucide::ExternalLink)
                    .label(link.label)
                    .on_click(move |_, _, cx| cx.open_url(url.as_ref()))
            }));
        let legal_section = wrap(
            "legal",
            div().child(
                field_set(neo_i18n::text("common.about.legal_title"))
                    .when(!legal_lines.is_empty(), |set| {
                        set.child(
                            v_flex()
                                .gap_1()
                                .children(legal_lines.into_iter().map(|l| line().child(l))),
                        )
                    })
                    .when(has_links, |set| set.child(legal_links))
                    .when(!legal_footnotes.is_empty(), |set| {
                        set.child(
                            v_flex()
                                .gap_1()
                                .children(legal_footnotes.into_iter().map(|l| line().child(l))),
                        )
                    }),
            ),
        );

        let mut root = v_flex().min_w_0().w_full().gap_6().child(hero);
        if let Some(updates_slot) = self.updates_slot {
            root = root.child(separator(cx)).child(updates_slot);
        }
        let mut root = root
            .child(separator(cx))
            .child(feedback_section)
            .child(separator(cx))
            .child(computer_section)
            .child(separator(cx))
            .child(legal_section);
        root.style().refine(&self.style);
        root
    }
}

// The 0.1 names, kept for one release: `neo_ui::neo_settings` re-exports them.

/// Zero-argument UI action callback for About action buttons.
#[deprecated(
    since = "0.2.0",
    note = "`About`'s setters take `impl Fn(&mut Window, &mut App)`"
)]
pub type NeoAboutActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Optional observer called whenever a copy button copies `(key, payload)`.
#[deprecated(
    since = "0.2.0",
    note = "use `About::on_copied(|copied: &Copied, window, cx| ..)`"
)]
pub type NeoAboutCopyObserver = Rc<dyn Fn(&str, &str, &mut Window, &mut App)>;

/// Optional wrapper for named About sections (`"feedback"`, `"computer"`, `"legal"`).
#[deprecated(
    since = "0.2.0",
    note = "`About::wrap_section` takes `impl Fn(&'static str, Div, &App) -> Div`"
)]
pub type NeoAboutSectionWrapper = Rc<dyn Fn(&'static str, Div, &App) -> Div>;

/// Visual tone for the optional release channel pill.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::ChannelStyle`")]
pub type NeoAboutChannelStyle = ChannelStyle;

/// App icon source rendered inside the `48x48` Hero squircle.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::AboutIcon`")]
pub type NeoAboutIcon = AboutIcon;

/// One way to reach the people behind the app, with a `&'static str` id.
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::settings::Contact::new(id, label, value).copy_tip(..)`"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeoContact {
    /// Stable id of the copy button, also passed to the copy observer.
    pub id: &'static str,
    pub label: SharedString,
    pub value: SharedString,
    /// Tooltip of the copy button.
    pub copy_tip: SharedString,
}

#[allow(deprecated)]
impl NeoContact {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            value: value.into(),
            copy_tip: neo_i18n::text("common.actions.copy"),
        }
    }

    pub fn copy_tip(mut self, tip: impl Into<SharedString>) -> Self {
        self.copy_tip = tip.into();
        self
    }
}

#[allow(deprecated)]
impl From<NeoContact> for Contact {
    fn from(contact: NeoContact) -> Self {
        Self {
            id: SharedString::new_static(contact.id),
            label: contact.label,
            value: contact.value,
            copy_tip: contact.copy_tip,
        }
    }
}

/// A link button in the legal section, with a `&'static str` id.
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::settings::AboutLink::new(id, label, url)`"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeoAboutLink {
    /// Stable element id of the button.
    pub id: &'static str,
    pub label: SharedString,
    pub url: SharedString,
}

#[allow(deprecated)]
impl NeoAboutLink {
    pub fn new(
        id: &'static str,
        label: impl Into<SharedString>,
        url: impl Into<SharedString>,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            url: url.into(),
        }
    }
}

#[allow(deprecated)]
impl From<NeoAboutLink> for AboutLink {
    fn from(link: NeoAboutLink) -> Self {
        Self {
            id: SharedString::new_static(link.id),
            label: link.label,
            url: link.url,
        }
    }
}

/// Product identity and host metadata rendered by [`render_neo_about`].
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::About::new(icon, name, version)`, with a setter for each field"
)]
#[allow(deprecated)]
pub struct NeoAboutProduct {
    pub icon: AboutIcon,
    pub name: SharedString,
    pub version: SharedString,
    pub channel_badge: Option<SharedString>,
    pub channel_style: ChannelStyle,
    /// Website opened by the hero's button; no button when empty.
    pub website_url: SharedString,
    /// What the website button says; the site's host when `None`.
    pub website_label: Option<SharedString>,
    pub os_summary: SharedString,
    pub data_dir_display: Option<SharedString>,
    pub version_report_override: Option<SharedString>,
    /// Line under the feedback title.
    pub feedback_desc: Option<SharedString>,
    pub contacts: Vec<NeoContact>,
    /// Legal notices, then [`NeoAboutProduct::legal_links`], then the footnotes.
    pub legal_lines: Vec<SharedString>,
    pub legal_links: Vec<NeoAboutLink>,
    pub legal_footnotes: Vec<SharedString>,
}

#[allow(deprecated)]
impl NeoAboutProduct {
    pub fn new(
        icon: AboutIcon,
        name: impl Into<SharedString>,
        version: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon,
            name: name.into(),
            version: version.into(),
            channel_badge: None,
            channel_style: ChannelStyle::Primary,
            website_url: SharedString::default(),
            website_label: None,
            os_summary: os_summary(),
            data_dir_display: None,
            version_report_override: None,
            feedback_desc: None,
            contacts: Vec::new(),
            legal_lines: Vec::new(),
            legal_links: Vec::new(),
            legal_footnotes: Vec::new(),
        }
    }

    pub fn channel_badge(mut self, badge: impl Into<SharedString>, style: ChannelStyle) -> Self {
        self.channel_badge = Some(badge.into());
        self.channel_style = style;
        self
    }

    pub fn website_label(mut self, label: impl Into<SharedString>) -> Self {
        self.website_label = Some(label.into());
        self
    }

    pub fn website_url(mut self, url: impl Into<SharedString>) -> Self {
        self.website_url = url.into();
        self
    }

    pub fn os_summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.os_summary = summary.into();
        self
    }

    pub fn data_dir_display(mut self, path: impl Into<SharedString>) -> Self {
        self.data_dir_display = Some(path.into());
        self
    }

    pub fn version_report_override(mut self, report: impl Into<SharedString>) -> Self {
        self.version_report_override = Some(report.into());
        self
    }

    /// Formats the plain bug-report string copied by "Copy version info".
    pub fn version_report(&self) -> String {
        version_report(
            &self.name,
            &self.version,
            self.channel_badge.as_ref(),
            &self.os_summary,
            self.version_report_override.as_ref(),
        )
    }

    pub fn feedback_desc(mut self, desc: impl Into<SharedString>) -> Self {
        self.feedback_desc = Some(desc.into());
        self
    }

    pub fn contacts(mut self, contacts: Vec<NeoContact>) -> Self {
        self.contacts = contacts;
        self
    }

    pub fn legal(
        mut self,
        lines: Vec<SharedString>,
        links: Vec<NeoAboutLink>,
        footnotes: Vec<SharedString>,
    ) -> Self {
        self.legal_lines = lines;
        self.legal_links = links;
        self.legal_footnotes = footnotes;
        self
    }
}

/// Optional interactive slots and button callbacks for [`render_neo_about`].
#[deprecated(
    since = "0.2.0",
    note = "set the slots and callbacks on the element: `About::updates_slot`, `on_open_logs`, `on_copied(&Copied)`…"
)]
#[allow(deprecated)]
#[derive(Default)]
pub struct NeoAboutActions {
    pub updates_slot: Option<AnyElement>,
    pub on_export_diagnostics: Option<NeoAboutActionCallback>,
    pub exporting_diagnostics: bool,
    pub on_open_logs: Option<NeoAboutActionCallback>,
    pub on_open_data_dir: Option<NeoAboutActionCallback>,
    pub feedback_url: Option<SharedString>,
    pub on_send_feedback: Option<NeoAboutActionCallback>,
    pub on_copy: Option<NeoAboutCopyObserver>,
    pub wrap_section: Option<NeoAboutSectionWrapper>,
}

#[allow(deprecated)]
impl NeoAboutActions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn updates_slot(mut self, slot: impl IntoElement) -> Self {
        self.updates_slot = Some(slot.into_any_element());
        self
    }

    pub fn on_export_diagnostics(
        mut self,
        exporting: bool,
        f: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.exporting_diagnostics = exporting;
        self.on_export_diagnostics = Some(Rc::new(f));
        self
    }

    pub fn on_open_logs(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open_logs = Some(Rc::new(f));
        self
    }

    pub fn on_open_data_dir(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open_data_dir = Some(Rc::new(f));
        self
    }

    pub fn feedback_url(mut self, url: impl Into<SharedString>) -> Self {
        self.feedback_url = Some(url.into());
        self
    }

    pub fn on_send_feedback(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_send_feedback = Some(Rc::new(f));
        self
    }

    pub fn on_copy(mut self, f: impl Fn(&str, &str, &mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(f));
        self
    }

    pub fn wrap_section(mut self, f: impl Fn(&'static str, Div, &App) -> Div + 'static) -> Self {
        self.wrap_section = Some(Rc::new(f));
        self
    }
}

#[allow(deprecated)]
impl About {
    /// The page the 0.1 product and actions describe.
    fn from_parts(product: NeoAboutProduct, actions: NeoAboutActions) -> Self {
        let on_copied = actions.on_copy.map(|observer| -> CopiedHandler {
            Rc::new(move |copied: &Copied, window: &mut Window, cx: &mut App| {
                observer(&copied.id, &copied.value, window, cx)
            })
        });
        Self {
            channel_badge: product.channel_badge,
            channel_style: product.channel_style,
            website_url: product.website_url,
            website_label: product.website_label,
            os_summary: product.os_summary,
            data_dir_display: product.data_dir_display,
            version_report_override: product.version_report_override,
            feedback_desc: product.feedback_desc,
            contacts: product.contacts.into_iter().map(Contact::from).collect(),
            legal_lines: product.legal_lines,
            legal_links: product
                .legal_links
                .into_iter()
                .map(AboutLink::from)
                .collect(),
            legal_footnotes: product.legal_footnotes,
            updates_slot: actions.updates_slot,
            on_export_diagnostics: actions.on_export_diagnostics,
            exporting_diagnostics: actions.exporting_diagnostics,
            on_open_logs: actions.on_open_logs,
            on_open_data_dir: actions.on_open_data_dir,
            feedback_url: actions.feedback_url,
            on_send_feedback: actions.on_send_feedback,
            on_copied,
            wrap_section: actions.wrap_section,
            ..Self::new(product.icon, product.name, product.version)
        }
    }
}

/// Renders the About page the product and actions describe.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::About::new(icon, name, version)`: `.website_url(..).on_copied(..)`"
)]
#[allow(deprecated)]
pub fn render_neo_about(
    product: NeoAboutProduct,
    actions: NeoAboutActions,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    About::from_parts(product, actions).into_section(window, cx)
}

/// A short description of this computer's system.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::os_summary`")]
pub fn fallback_os_summary() -> SharedString {
    os_summary()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn the_website_button_names_the_site_it_opens() {
        assert_eq!(website_host("https://neomc.dev").as_ref(), "neomc.dev");
        assert_eq!(
            website_host("https://neomc.dev/launcher").as_ref(),
            "neomc.dev"
        );
        assert_eq!(
            website_host("https://www.example.com/?a=1").as_ref(),
            "example.com"
        );
        assert_eq!(website_host("example.org").as_ref(), "example.org");
    }

    #[::core::prelude::v1::test]
    fn the_about_page_starts_without_product_content_and_reports_its_version() {
        let about = About::new(AboutIcon::from_element(div()), "Demo App", "0.1.1")
            .channel_badge("Beta")
            .channel_style(ChannelStyle::Primary);
        assert!(about.website_url.is_empty());
        assert!(about.contacts.is_empty() && about.legal_lines.is_empty());
        assert!(about.legal_links.is_empty() && about.legal_footnotes.is_empty());

        let report = about.version_report();
        assert!(report.starts_with("Demo App 0.1.1 (Beta)\n"));
        let about = about.version_report_override("custom");
        assert_eq!(about.version_report(), "custom");

        let about = about.contacts(vec![
            Contact::new("copy-chat", "Chat", "12345").copy_tip("Copy"),
        ]);
        assert_eq!(about.contacts.len(), 1);
    }

    #[::core::prelude::v1::test]
    fn a_contact_and_a_link_are_made_from_what_they_show() {
        let locale = crate::test_locale("zh-CN");
        let chat = Contact::new("copy-chat", "交流群", "12345");
        assert_eq!(
            chat,
            Contact {
                id: "copy-chat".into(),
                label: "交流群".into(),
                value: "12345".into(),
                copy_tip: "复制".into(),
            }
        );
        assert_eq!(chat.copy_tip("复制群号").copy_tip.as_ref(), "复制群号");
        locale.set("en");
        assert_eq!(
            Contact::new("copy-chat", "Chat", "12345").copy_tip.as_ref(),
            "Copy"
        );

        assert_eq!(
            AboutLink::new("license", "License", "https://example.com/LICENSE"),
            AboutLink {
                id: "license".into(),
                label: "License".into(),
                url: "https://example.com/LICENSE".into(),
            }
        );
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn the_0_1_product_and_actions_carry_over_to_the_element() {
        let _locale = crate::test_locale("en");
        let product = NeoAboutProduct::new(NeoAboutIcon::from_element(div()), "Demo", "1.0")
            .channel_badge("Canary", NeoAboutChannelStyle::Warning)
            .website_url("https://example.com")
            .website_label("example")
            .os_summary("Linux, x86_64")
            .data_dir_display("/data")
            .feedback_desc("Tell us")
            .contacts(vec![NeoContact::new("copy-chat", "Chat", "12345")])
            .legal(
                vec!["GPL".into()],
                vec![NeoAboutLink::new(
                    "license",
                    "License",
                    "https://example.com/L",
                )],
                vec!["Note".into()],
            );
        let report = product.version_report();
        let actions = NeoAboutActions::new()
            .on_export_diagnostics(true, |_, _| {})
            .on_open_logs(|_, _| {})
            .feedback_url("https://example.com/issues")
            .on_copy(|_, _, _, _| {});
        let about = About::from_parts(product, actions);
        assert_eq!(about.version_report(), report);
        assert_eq!(report, "Demo 1.0 (Canary)\nLinux, x86_64");
        assert_eq!(about.channel_style, ChannelStyle::Warning);
        assert_eq!(about.website_label.as_deref(), Some("example"));
        assert_eq!(about.data_dir_display.as_deref(), Some("/data"));
        assert_eq!(about.feedback_desc.as_deref(), Some("Tell us"));
        assert_eq!(about.contacts, [Contact::new("copy-chat", "Chat", "12345")]);
        assert_eq!(
            about.legal_links,
            [AboutLink::new(
                "license",
                "License",
                "https://example.com/L"
            )]
        );
        assert_eq!(
            (about.legal_lines.len(), about.legal_footnotes.len()),
            (1, 1)
        );
        assert!(about.exporting_diagnostics && about.on_export_diagnostics.is_some());
        assert!(about.on_open_logs.is_some() && about.on_open_data_dir.is_none());
        assert!(about.on_copied.is_some() && about.feedback_url.is_some());
        assert_eq!(fallback_os_summary(), os_summary());
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod copies {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render,
        SharedString, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{About, AboutIcon, Contact};
    use crate::Copied;

    /// An About page with one contact, and what was copied from it.
    struct Page {
        copied: Rc<RefCell<Vec<Copied>>>,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let copied = self.copied.clone();
            div().size_full().child(
                About::new(AboutIcon::from_element(div()), "Demo", "1.0")
                    .os_summary("Linux, x86_64")
                    .contacts(vec![Contact::new("copy-chat", "Chat", "12345")])
                    .on_copied(move |what: &Copied, _, _| copied.borrow_mut().push(what.clone())),
            )
        }
    }

    /// The 0.1 About page, drawn by `render_neo_about`, and what its copy
    /// observer was told.
    struct OldPage {
        copied: Rc<RefCell<Vec<(String, String)>>>,
    }

    impl Render for OldPage {
        #[allow(deprecated)]
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            use super::{
                NeoAboutActions, NeoAboutIcon, NeoAboutProduct, NeoContact, render_neo_about,
            };

            let copied = self.copied.clone();
            let product = NeoAboutProduct::new(NeoAboutIcon::from_element(div()), "Demo", "1.0")
                .os_summary("Linux, x86_64")
                .contacts(vec![NeoContact::new("copy-chat", "Chat", "12345")]);
            let actions = NeoAboutActions::new().on_copy(move |id, value, _, _| {
                copied.borrow_mut().push((id.to_owned(), value.to_owned()))
            });
            div()
                .size_full()
                .child(render_neo_about(product, actions, window, cx))
        }
    }

    async fn open<V: Render>(
        cx: &mut TestAppContext,
        view: impl FnOnce(&mut Context<V>) -> V + 'static,
    ) -> AnyWindowHandle {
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
                            size(px(900.), px(900.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| cx.new(view),
                )
            })
            .await
            .expect("open test window");
        window
    }

    fn click(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        })
        .expect("window is open");
        cx.run_until_parked();
    }

    #[gpui_kit::test]
    async fn each_copy_says_which_button_and_what_it_copied(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let copied = Rc::new(RefCell::new(Vec::new()));
        let log = copied.clone();
        let window = open(cx, move |_| Page { copied: log }).await;
        click("copy-chat", window, cx);
        assert_eq!(
            cx.read_from_clipboard()
                .and_then(|item| item.text())
                .as_deref(),
            Some("12345")
        );
        click("neo-about-copy-version-info", window, cx);
        let said = |id: &'static str, value: &str| Copied {
            id: SharedString::new_static(id),
            value: SharedString::from(value.to_owned()),
        };
        assert_eq!(
            *copied.borrow(),
            [
                said("copy-chat", "12345"),
                said("copy-version-info", "Demo 1.0\nLinux, x86_64")
            ]
        );
    }

    #[gpui_kit::test]
    async fn the_0_1_render_fn_draws_the_element_and_forwards_the_copies(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let copied = Rc::new(RefCell::new(Vec::new()));
        let log = copied.clone();
        let window = open(cx, move |_| OldPage { copied: log }).await;
        click("copy-chat", window, cx);
        click("neo-about-copy-version-info", window, cx);
        assert_eq!(
            *copied.borrow(),
            [
                ("copy-chat".to_owned(), "12345".to_owned()),
                (
                    "copy-version-info".to_owned(),
                    "Demo 1.0\nLinux, x86_64".to_owned()
                )
            ]
        );
    }
}
