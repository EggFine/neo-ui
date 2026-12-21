// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared open-editorial About section (`render_neo_about`), with no outer
//! bordered box card and no tech-stack line. Everything product-specific (the
//! website, the contacts, the legal notices) comes from the host app:
//! 1. Hero: `48x48` squircle app icon + bold product name + `版本 X.Y.Z` +
//!    optional channel pill (`Beta` / `Canary`) + right-aligned website button
//! 2. Optional `updates_slot` (so a host can inject its self-updater)
//! 3. `separator` -> **反馈**: the host's description and [`NeoContact`]s, each with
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
use crate::{Button, Tag, field_set, separator};

/// Zero-argument UI action callback for About action buttons.
pub type NeoAboutActionCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Optional observer called whenever a copy button copies `(key, payload)`.
pub type NeoAboutCopyObserver = Rc<dyn Fn(&str, &str, &mut Window, &mut App)>;

/// Optional wrapper for named About sections (`"feedback"`, `"computer"`, `"legal"`),
/// e.g. for NCL's settings search highlight ring.
pub type NeoAboutSectionWrapper = Rc<dyn Fn(&'static str, Div, &App) -> Div>;

/// One way to reach the people behind the app (a chat group, a social account),
/// shown with a copy button on the About page and in the channel popover.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeoContact {
    /// Stable id of the copy button, also passed to [`NeoAboutCopyObserver`].
    pub id: &'static str,
    pub label: SharedString,
    pub value: SharedString,
    /// Tooltip of the copy button.
    pub copy_tip: SharedString,
}

impl NeoContact {
    /// A way to reach the people behind the app, `label` saying what it is
    /// (a chat group) and `value` what is copied (its number). The copy
    /// button's tooltip says "Copy", in the language chosen when this is
    /// made, until [`Self::copy_tip`] says more.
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

    /// The copy button's tooltip, such as "Copy the group number".
    pub fn copy_tip(mut self, tip: impl Into<SharedString>) -> Self {
        self.copy_tip = tip.into();
        self
    }
}

/// A link button in the legal section (a license, terms of use…).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NeoAboutLink {
    /// Stable element id of the button.
    pub id: &'static str,
    pub label: SharedString,
    pub url: SharedString,
}

impl NeoAboutLink {
    /// A button called `label` that opens `url`.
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

/// Visual tone for the optional release channel pill (`Beta` / `Canary`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NeoAboutChannelStyle {
    #[default]
    Primary,
    Warning,
    Secondary,
}

/// App icon source rendered inside the `48x48` Hero squircle.
pub enum NeoAboutIcon {
    Image(Arc<Image>),
    RenderImage(Arc<RenderImage>),
    Element(AnyElement),
}

impl NeoAboutIcon {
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

/// What the website button says when the app names nothing else: the site
/// it opens, without scheme, `www.` or path (`https://www.example.com/a`
/// reads `example.com`).
pub fn website_host(url: &str) -> SharedString {
    let bare = url.trim();
    let bare = bare.split_once("://").map_or(bare, |(_, rest)| rest);
    let bare = bare.strip_prefix("www.").unwrap_or(bare);
    let host = bare.split(['/', '?', '#']).next().unwrap_or(bare);
    SharedString::from(host.to_string())
}

/// Builds a concise cross-platform fallback OS description (`"Windows, x86_64"`).
pub fn fallback_os_summary() -> SharedString {
    let os = match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    };
    format!("{os}, {}", std::env::consts::ARCH).into()
}

/// Product identity and host metadata rendered by [`render_neo_about`].
pub struct NeoAboutProduct {
    pub icon: NeoAboutIcon,
    pub name: SharedString,
    pub version: SharedString,
    pub channel_badge: Option<SharedString>,
    pub channel_style: NeoAboutChannelStyle,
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

impl NeoAboutProduct {
    pub fn new(
        icon: NeoAboutIcon,
        name: impl Into<SharedString>,
        version: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon,
            name: name.into(),
            version: version.into(),
            channel_badge: None,
            channel_style: NeoAboutChannelStyle::Primary,
            website_url: SharedString::default(),
            website_label: None,
            os_summary: fallback_os_summary(),
            data_dir_display: None,
            version_report_override: None,
            feedback_desc: None,
            contacts: Vec::new(),
            legal_lines: Vec::new(),
            legal_links: Vec::new(),
            legal_footnotes: Vec::new(),
        }
    }

    pub fn channel_badge(
        mut self,
        badge: impl Into<SharedString>,
        style: NeoAboutChannelStyle,
    ) -> Self {
        self.channel_badge = Some(badge.into());
        self.channel_style = style;
        self
    }

    /// What the website button says instead of the site's host.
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

    /// Formats the plain bug-report string copied by "Copy Version Info".
    pub fn version_report(&self) -> String {
        if let Some(custom) = &self.version_report_override {
            return custom.to_string();
        }
        match &self.channel_badge {
            Some(badge) if !badge.trim().is_empty() => {
                format!("{} {} ({})\n{}", self.name, self.version, badge, self.os_summary)
            }
            _ => format!("{} {}\n{}", self.name, self.version, self.os_summary),
        }
    }

    pub fn feedback_desc(mut self, desc: impl Into<SharedString>) -> Self {
        self.feedback_desc = Some(desc.into());
        self
    }

    pub fn contacts(mut self, contacts: Vec<NeoContact>) -> Self {
        self.contacts = contacts;
        self
    }

    /// The legal section: `lines`, then a row of `links`, then `footnotes`.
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

/// Copies `payload`, confirms it under `key` for a moment, and tells the
/// app's observer.
fn trigger_copy_flash(
    state: &Entity<CopyFlash<&'static str>>,
    key: &'static str,
    payload: &str,
    observer: Option<&NeoAboutCopyObserver>,
    window: &mut Window,
    cx: &mut App,
) {
    copy_and_flash(state, key, payload, window, cx);
    if let Some(cb) = observer {
        cb(key, payload, window, cx);
    }
}

/// Renders the shared open-editorial About section with zero outer bordered
/// box card; every product-specific line comes from `product`.
pub fn render_neo_about(
    product: NeoAboutProduct,
    actions: NeoAboutActions,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let copied_state =
        window.use_keyed_state("neo-about-copied-flash", cx, |_, _| CopyFlash::<&'static str>::default());
    let active_copied = copied_state.read(cx).key().copied();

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

    let version_report = product.version_report();
    let website_url = product.website_url.clone();
    let website_said = product
        .website_label
        .clone()
        .unwrap_or_else(|| website_host(&website_url));
    let feedback_desc = product.feedback_desc.clone();
    let contacts_list = product.contacts.clone();
    let legal_lines = product.legal_lines.clone();
    let legal_link_list = product.legal_links.clone();
    let has_links = !legal_link_list.is_empty();
    let legal_footnotes = product.legal_footnotes.clone();

    let icon_radius = radius_xl(cx);
    let icon_el: AnyElement = match product.icon {
        NeoAboutIcon::Image(image) => img(image)
            .size(px(48.))
            .flex_shrink_0()
            .rounded(icon_radius)
            .into_any_element(),
        NeoAboutIcon::RenderImage(image) => img(image)
            .size(px(48.))
            .flex_shrink_0()
            .rounded(icon_radius)
            .into_any_element(),
        NeoAboutIcon::Element(el) => div()
            .size(px(48.))
            .flex_shrink_0()
            .rounded(icon_radius)
            .overflow_hidden()
            .child(el)
            .into_any_element(),
    };

    let channel_pill = product.channel_badge.map(|badge| match product.channel_style {
        NeoAboutChannelStyle::Primary => Tag::chip()
            .small()
            .bg(primary.opacity(0.15))
            .text_color(primary)
            .font_medium()
            .child(badge),
        NeoAboutChannelStyle::Warning => Tag::warning().small().child(badge),
        NeoAboutChannelStyle::Secondary => Tag::secondary().small().child(badge),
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
                        .child(product.name),
                )
                .child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(BODY)
                                .text_color(quiet)
                                .child(neo_i18n::text_with(
                                    "common.about.version",
                                    &[("version", product.version.as_ref())],
                                )),
                        )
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
        .map(|c| (c.id, c.label.clone(), c.value.clone(), c.copy_tip.clone()))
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
                .children(places.iter().map(|(_, label, ..)| cell().child(label.clone()))),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_1()
                .font_medium()
                .text_color(strong)
                .children(places.iter().map(|(_, _, value, _)| cell().child(value.clone()))),
        )
        .child(v_flex().flex_shrink_0().gap_1().children(places.iter().map(
            |(id, _, value, tip)| {
                let (key, value) = (*id, value.clone());
                let is_copied = active_copied == Some(key);
                let flash_state = copied_state.clone();
                let observer = actions.on_copy.clone();
                let btn = Button::new(key)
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
                            key,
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

    let version_copied = active_copied == Some("copy-version-info");
    let version_flash = copied_state.clone();
    let version_observer = actions.on_copy.clone();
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
                "copy-version-info",
                &version_report,
                version_observer.as_ref(),
                window,
                cx,
            );
        });

    let export_btn = actions.on_export_diagnostics.map(|cb| {
        Button::new("neo-about-export-diagnostics")
            .outline()
            .small()
            .icon(Lucide::FileArchive)
            .label(neo_i18n::text("common.about.export_diag"))
            .loading(actions.exporting_diagnostics)
            .on_click(move |_, window, cx| cb(window, cx))
    });

    let open_logs_btn = actions.on_open_logs.map(|cb| {
        Button::new("neo-about-open-logs")
            .outline()
            .small()
            .icon(Lucide::FolderOpen)
            .label(neo_i18n::text("common.about.open_logs"))
            .on_click(move |_, window, cx| cb(window, cx))
    });

    let open_data_btn = actions.on_open_data_dir.map(|cb| {
        Button::new("neo-about-open-data-dir")
            .outline()
            .small()
            .icon(Lucide::FolderOpen)
            .label(neo_i18n::text("common.about.open_data_dir"))
            .on_click(move |_, window, cx| cb(window, cx))
    });

    let send_feedback_btn = match (actions.on_send_feedback, actions.feedback_url) {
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
        match &actions.wrap_section {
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
                        .child(product.os_summary),
                ),
        )
        .when_some(product.data_dir_display, |col, data_dir| {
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

    let legal_links = h_flex().flex_wrap().gap_2().children(legal_link_list.into_iter().map(
        |link| {
            let url = link.url;
            Button::new(link.id)
                .outline()
                .small()
                .icon(Lucide::ExternalLink)
                .label(link.label)
                .on_click(move |_, _, cx| cx.open_url(url.as_ref()))
        },
    ));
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
    if let Some(updates_slot) = actions.updates_slot {
        root = root.child(separator(cx)).child(updates_slot);
    }
    root.child(separator(cx))
        .child(feedback_section)
        .child(separator(cx))
        .child(computer_section)
        .child(separator(cx))
        .child(legal_section)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn the_website_button_names_the_site_it_opens() {
        assert_eq!(website_host("https://neomc.dev").as_ref(), "neomc.dev");
        assert_eq!(website_host("https://neomc.dev/launcher").as_ref(), "neomc.dev");
        assert_eq!(website_host("https://www.example.com/?a=1").as_ref(), "example.com");
        assert_eq!(website_host("example.org").as_ref(), "example.org");
    }

    #[::core::prelude::v1::test]
    fn neo_about_product_starts_without_product_content_and_reports_its_version() {
        let product = NeoAboutProduct::new(NeoAboutIcon::from_element(div()), "Demo App", "0.1.1")
            .channel_badge("Beta", NeoAboutChannelStyle::Primary);
        assert!(product.website_url.is_empty());
        assert!(product.contacts.is_empty() && product.legal_lines.is_empty());
        assert!(product.legal_links.is_empty() && product.legal_footnotes.is_empty());

        let report = product.version_report();
        assert!(report.starts_with("Demo App 0.1.1 (Beta)\n"));

        let product = product.contacts(vec![NeoContact {
            id: "copy-chat",
            label: "Chat".into(),
            value: "12345".into(),
            copy_tip: "Copy".into(),
        }]);
        assert_eq!(product.contacts.len(), 1);
    }

    #[::core::prelude::v1::test]
    fn a_contact_and_a_link_are_made_from_what_they_show() {
        let locale = crate::test_locale("zh-CN");
        let chat = NeoContact::new("copy-chat", "交流群", "12345");
        assert_eq!(
            chat,
            NeoContact {
                id: "copy-chat",
                label: "交流群".into(),
                value: "12345".into(),
                copy_tip: "复制".into(),
            }
        );
        assert_eq!(chat.copy_tip("复制群号").copy_tip.as_ref(), "复制群号");
        locale.set("en");
        assert_eq!(
            NeoContact::new("copy-chat", "Chat", "12345")
                .copy_tip
                .as_ref(),
            "Copy"
        );

        assert_eq!(
            NeoAboutLink::new("license", "License", "https://example.com/LICENSE"),
            NeoAboutLink {
                id: "license",
                label: "License".into(),
                url: "https://example.com/LICENSE".into(),
            }
        );
    }
}
