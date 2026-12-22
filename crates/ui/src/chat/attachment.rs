// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What goes with a prompt besides its words: [`PromptAttachment`], a file,
//! a picture or a long text pasted in, with the state the app says it is
//! in ([`AttachmentStatus`]); why one the person offered was turned away
//! ([`RefusedAttachment`]); and the chip each is drawn as, above the text.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{ATTACHMENT_CHIP, BODY, CONTROL_SM, TypeScale as _, radius_lg, radius_md};

use crate::format::{format_bytes, format_thousands};
use crate::{Button, Progress, Spinner, ui_text};

/// The largest picture on disk a chip draws a thumbnail of. A larger one
/// shows the picture's icon, as decoding it would cost more than a chip is
/// worth.
const THUMBNAIL_MAX_BYTES: u64 = 16 * 1024 * 1024;

/// The extensions a file is taken to be a picture by, for its icon and its
/// thumbnail.
const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "tif", "tiff", "ico",
];

/// Which attachment is which, from frame to frame and to the app: given
/// once, when the attachment is made, and never given to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AttachmentId(u64);

impl AttachmentId {
    fn next() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    /// The number it is, to key an app's own records by.
    pub fn as_u64(self) -> u64 {
        self.0
    }
}

/// What an attachment holds, which decides its icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AttachmentKind {
    /// A picture: a file with a picture's extension, or one pasted in.
    Image,
    /// Any other file.
    File,
    /// A long text that was pasted, kept apart from the words typed.
    Text,
}

/// Where an attachment's content is.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AttachmentContent {
    /// A file on disk, which the app reads when it sends it.
    File(PathBuf),
    /// A picture's bytes, as the clipboard gave them.
    Image(Arc<Image>),
    /// A text, as it was pasted.
    Text(SharedString),
}

/// How an attachment came to be in the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AttachmentOrigin {
    /// The app put it there ([`PromptInputState::add_attachment`](super::PromptInputState::add_attachment)).
    App,
    /// Pasted from the clipboard.
    Pasted,
    /// Dropped on the box.
    Dropped,
    /// Chosen in the platform's file dialog.
    Picked,
}

/// Where an attachment is on its way to the model, as the app says
/// ([`PromptInputState::set_attachment_status`](super::PromptInputState::set_attachment_status)).
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum AttachmentStatus {
    /// Ready to go with the prompt.
    #[default]
    Ready,
    /// Going up: how far, from 0 to 1, when the app knows. Nothing is sent
    /// while one is.
    Uploading {
        /// How far it has got, from 0 to 1.
        progress: Option<f32>,
    },
    /// It did not go up: why, in words the person can read, when the app
    /// knows. Its chip offers to try again; nothing is sent while one has
    /// failed.
    Failed {
        /// What went wrong.
        reason: Option<SharedString>,
    },
}

impl AttachmentStatus {
    /// Going up, `progress` (0 to 1) of the way when it is known.
    pub fn uploading(progress: Option<f32>) -> Self {
        Self::Uploading {
            progress: progress.map(|progress| {
                if progress.is_nan() {
                    0.
                } else {
                    progress.clamp(0., 1.)
                }
            }),
        }
    }

    /// Did not go up, for `reason` when there is one.
    pub fn failed(reason: Option<SharedString>) -> Self {
        Self::Failed { reason }
    }

    /// Whether it is still going up.
    pub fn is_uploading(&self) -> bool {
        matches!(self, Self::Uploading { .. })
    }

    /// Whether it did not go up.
    pub fn is_failed(&self) -> bool {
        matches!(self, Self::Failed { .. })
    }
}

/// Something that goes with a prompt besides its words: a file, a picture,
/// or a long text that was pasted in. It is drawn as a chip above the text,
/// with its name, its size, an icon (a thumbnail for a picture) and a
/// button that takes it away.
///
/// ```ignore
/// PromptAttachment::file("/home/ada/report.pdf")         // name and size from the file
/// PromptAttachment::image(Arc::new(image), "chart.png")  // a picture's bytes
/// PromptAttachment::text(long_text)                       // "Pasted text, 3,214 characters"
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct PromptAttachment {
    id: AttachmentId,
    name: SharedString,
    size: Option<u64>,
    kind: AttachmentKind,
    content: AttachmentContent,
    status: AttachmentStatus,
    origin: AttachmentOrigin,
}

impl PromptAttachment {
    fn made(
        name: SharedString,
        size: Option<u64>,
        kind: AttachmentKind,
        content: AttachmentContent,
    ) -> Self {
        Self {
            id: AttachmentId::next(),
            name,
            size,
            kind,
            content,
            status: AttachmentStatus::Ready,
            origin: AttachmentOrigin::App,
        }
    }

    /// The file at `path`, named by its file name, a picture when its
    /// extension is a picture's, and as large as the file system says it
    /// is now (no size when it cannot say).
    pub fn file(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let size = std::fs::metadata(&path)
            .ok()
            .filter(|meta| meta.is_file())
            .map(|meta| meta.len());
        let kind = if is_image_path(&path) {
            AttachmentKind::Image
        } else {
            AttachmentKind::File
        };
        Self::made(name.into(), size, kind, AttachmentContent::File(path))
    }

    /// A picture's bytes, named `name`.
    pub fn image(image: Arc<Image>, name: impl Into<SharedString>) -> Self {
        let size = Some(image.bytes.len() as u64);
        Self::made(
            name.into(),
            size,
            AttachmentKind::Image,
            AttachmentContent::Image(image),
        )
    }

    /// A text, kept apart from the words typed: "Pasted text", with how
    /// many characters it has.
    pub fn text(text: impl Into<SharedString>) -> Self {
        let text = text.into();
        let size = Some(text.len() as u64);
        Self::made(
            ui_text!("prompt.pasted_text"),
            size,
            AttachmentKind::Text,
            AttachmentContent::Text(text),
        )
    }

    /// The same attachment under another name.
    pub fn with_name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = name.into();
        self
    }

    /// The same attachment, `bytes` large.
    pub fn with_size(mut self, bytes: u64) -> Self {
        self.size = Some(bytes);
        self
    }

    /// The same attachment, in `status`.
    pub fn with_status(mut self, status: AttachmentStatus) -> Self {
        self.status = status;
        self
    }

    pub(super) fn with_origin(mut self, origin: AttachmentOrigin) -> Self {
        self.origin = origin;
        self
    }

    pub(super) fn set_status(&mut self, status: AttachmentStatus) {
        self.status = status;
    }

    /// Which attachment it is.
    pub fn id(&self) -> AttachmentId {
        self.id
    }

    /// Its name, as its chip shows it.
    pub fn name(&self) -> &SharedString {
        &self.name
    }

    /// How large it is, in bytes, when that is known.
    pub fn size(&self) -> Option<u64> {
        self.size
    }

    /// What it holds.
    pub fn kind(&self) -> AttachmentKind {
        self.kind
    }

    /// Where its content is.
    pub fn content(&self) -> &AttachmentContent {
        &self.content
    }

    /// The file it is, for one on disk.
    pub fn path(&self) -> Option<&Path> {
        match &self.content {
            AttachmentContent::File(path) => Some(path),
            _ => None,
        }
    }

    /// Where it is on its way to the model.
    pub fn status(&self) -> &AttachmentStatus {
        &self.status
    }

    /// How it came to be in the box.
    pub fn origin(&self) -> AttachmentOrigin {
        self.origin
    }

    /// The extension it is known by, in lower case: the file's, or the
    /// picture's format's; none for a text.
    pub(super) fn extension(&self) -> Option<String> {
        match &self.content {
            AttachmentContent::File(path) => path
                .extension()
                .map(|extension| extension.to_string_lossy().to_lowercase()),
            AttachmentContent::Image(image) => Some(image.format.extension().to_owned()),
            AttachmentContent::Text(_) => None,
        }
    }

    /// What its chip says under its name: how large it is, or how many
    /// characters a text has.
    fn measure(&self) -> Option<SharedString> {
        match &self.content {
            AttachmentContent::Text(text) => Some(match text.chars().count() {
                1 => ui_text!("prompt.one_character"),
                count => ui_text!("prompt.characters", count = format_thousands(count as u64)),
            }),
            _ => self.size.map(|size| format_bytes(size).into()),
        }
    }

    /// What a screen reader hears of its chip: its name, its size and how
    /// it is getting on.
    pub(super) fn said(&self) -> SharedString {
        let mut parts: Vec<SharedString> = vec![self.name.clone()];
        parts.extend(self.measure());
        match &self.status {
            AttachmentStatus::Ready => {}
            AttachmentStatus::Uploading { .. } => parts.push(uploading_words(&self.status)),
            AttachmentStatus::Failed { reason } => {
                parts.push(reason.clone().unwrap_or_else(|| ui_text!("prompt.failed")))
            }
        }
        let separator = ui_text!("prompt.separator");
        parts.join(separator.as_ref()).into()
    }
}

/// Whether `path` names a picture, by its extension.
fn is_image_path(path: &Path) -> bool {
    path.extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .is_some_and(|extension| IMAGE_EXTENSIONS.contains(&extension.as_str()))
}

/// "Uploading…", or "Uploading 40%" when how far is known.
fn uploading_words(status: &AttachmentStatus) -> SharedString {
    match status {
        AttachmentStatus::Uploading {
            progress: Some(progress),
        } => ui_text!(
            "prompt.uploading_part",
            percent = format!("{:.0}", progress * 100.)
        ),
        _ => ui_text!("prompt.uploading"),
    }
}

/// Why something the person offered was not attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RefusalReason {
    /// Not one of the kinds the box takes
    /// ([`PromptInputState::accept_extensions`](super::PromptInputState::accept_extensions)),
    /// or a folder.
    Kind,
    /// The box holds as many as it takes
    /// ([`PromptInputState::max_attachments`](super::PromptInputState::max_attachments)).
    TooMany,
    /// Larger than the box takes
    /// ([`PromptInputState::max_attachment_size`](super::PromptInputState::max_attachment_size)).
    TooLarge,
}

/// Something the person pasted, dropped or chose that was not attached, and
/// why: the app tells them.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RefusedAttachment {
    /// What was offered, as it would have been attached.
    pub attachment: PromptAttachment,
    /// Why it was not.
    pub reason: RefusalReason,
}

/// What one of a chip's buttons does.
pub(super) type ChipAction = Box<dyn Fn(&mut Window, &mut App)>;

/// What an attachment's chip does when pressed, given to it by the box.
pub(super) struct ChipActions {
    pub(super) remove: ChipAction,
    pub(super) retry: ChipAction,
}

/// The chip `attachment` is drawn as: its icon or thumbnail, its name, how
/// large it is or how it is getting on, and buttons to take it away and,
/// once it failed, to try again.
pub(super) fn chip(
    attachment: &PromptAttachment,
    actions: ChipActions,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let key = attachment.id.as_u64();
    let failed = attachment.status.is_failed();
    let edge = if failed {
        crate::mixed(theme.danger, 0.5, theme.background)
    } else {
        theme.border
    };
    let name = attachment.name.clone();
    let detail: AnyElement = match &attachment.status {
        AttachmentStatus::Uploading {
            progress: Some(progress),
        } => Progress::new(ElementId::NamedInteger("neo-prompt-progress".into(), key))
            .accessibility_label(ui_text!("prompt.uploading_name", name = name.clone()))
            .value(progress * 100.)
            .into_any_element(),
        AttachmentStatus::Uploading { progress: None } => {
            Spinner::new(ElementId::NamedInteger("neo-prompt-working".into(), key))
                .xsmall()
                .label(ui_text!("prompt.uploading"))
                .into_any_element()
        }
        AttachmentStatus::Failed { reason } => div()
            .text_caption()
            .text_color(theme.danger)
            .truncate()
            .child(reason.clone().unwrap_or_else(|| ui_text!("prompt.failed")))
            .into_any_element(),
        AttachmentStatus::Ready => div()
            .text_caption()
            .text_color(theme.muted_foreground)
            .truncate()
            .children(attachment.measure())
            .into_any_element(),
    };
    let ChipActions { remove, retry } = actions;
    let retry = failed.then(|| {
        Button::new(ElementId::NamedInteger("neo-prompt-retry".into(), key))
            .ghost()
            .xsmall()
            .icon(IconName::RefreshCw)
            .tooltip(ui_text!("common.actions.retry"))
            .accessibility_label(ui_text!("prompt.retry", name = name.clone()))
            .on_click(move |_, window, cx| retry(window, cx))
    });
    let remove = Button::new(ElementId::NamedInteger("neo-prompt-remove".into(), key))
        .ghost()
        .xsmall()
        .icon(IconName::X)
        .tooltip(ui_text!("prompt.remove_short"))
        .accessibility_label(ui_text!("prompt.remove", name = name.clone()))
        .on_click(move |_, window, cx| remove(window, cx));
    h_flex()
        .id(ElementId::NamedInteger("neo-prompt-chip".into(), key))
        .test_support()
        .role(Role::ListItem)
        .aria_label(attachment.said())
        .max_w(ATTACHMENT_CHIP)
        .min_w_0()
        .items_center()
        .gap_2()
        .pl_1()
        .pr_0p5()
        .py_1()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(edge)
        .bg(theme.background)
        .child(preview(attachment, window, cx))
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .text_size(BODY)
                        .text_color(theme.foreground)
                        .truncate()
                        .child(name),
                )
                .child(detail),
        )
        .children(retry)
        .child(remove)
        .into_any_element()
}

/// What stands for the attachment at the start of its chip: a thumbnail
/// of a picture that is cheap to draw, else its kind's icon.
fn preview(attachment: &PromptAttachment, window: &Window, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let side = CONTROL_SM.to_pixels(window.rem_size());
    let icon = match attachment.kind {
        AttachmentKind::Image => IconName::Image,
        AttachmentKind::Text => IconName::FileText,
        AttachmentKind::File => IconName::File,
    };
    let source: Option<ImageSource> = match &attachment.content {
        AttachmentContent::Image(image) => Some(image.clone().into()),
        AttachmentContent::File(path)
            if attachment.kind == AttachmentKind::Image
                && attachment
                    .size
                    .is_some_and(|size| size <= THUMBNAIL_MAX_BYTES) =>
        {
            Some(path.clone().into())
        }
        _ => None,
    };
    let muted = theme.muted_foreground;
    let frame = div()
        .size(side)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(radius_md(cx))
        .bg(theme.muted)
        .text_color(muted);
    match source {
        Some(source) => frame
            .child(
                img(source)
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .with_fallback(move || {
                        // A picture that cannot be had shows the icon, in
                        // the middle as it would be without one.
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(muted)
                            .child(Icon::new(icon).size_4())
                            .into_any_element()
                    }),
            )
            .into_any_element(),
        None => frame.child(Icon::new(icon).size_4()).into_any_element(),
    }
}
