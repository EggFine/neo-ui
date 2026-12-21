// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared floating unsaved-changes bar (`src/components/save-bar.tsx`):
//! - Displays unsaved indicator, validation block reason (`blocked_reason`),
//!   save failure (`error` / `failure`), or brief `"Saved"` confirmation (`1.2s`).
//! - Plays smooth slide+fade **enter (`180ms ease_out_quint`) AND exit (`120ms ease_in_quad`)**
//!   animations, preserving outgoing visuals during exit before unmounting to `0` idle frames!

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BASE, BODY, FAST, Motion, ease_in_quad, ease_out_quint};
use rust_i18n::t;

use crate::{Button, floating, keyboard_focus};

const SAVED_FLASH_DURATION: Duration = Duration::from_millis(1200);
const SLIDE_OFFSET_PX: f32 = 12.0;

#[derive(Clone, PartialEq, Eq)]
enum BarMessage {
    Unsaved(SharedString),
    Saved(SharedString),
    Trouble {
        title: SharedString,
        detail: SharedString,
    },
}

impl Default for BarMessage {
    fn default() -> Self {
        Self::Unsaved(SharedString::from(t!("save_bar.unsaved").into_owned()))
    }
}

struct SaveBarMemory {
    was_saving: bool,
    auto_saved: bool,
    _flash_task: Option<Task<()>>,
    shown: bool,
    from_progress: f32,
    target_progress: f32,
    anim_started_at: Option<Instant>,
    anim_duration: Duration,
    entering: bool,
    last_message: BarMessage,
    last_dismiss_only: bool,
    dismissed_failure: Option<(SharedString, SharedString)>,
}

impl Default for SaveBarMemory {
    fn default() -> Self {
        Self {
            was_saving: false,
            auto_saved: false,
            _flash_task: None,
            shown: false,
            from_progress: 0.0,
            target_progress: 0.0,
            anim_started_at: None,
            anim_duration: BASE,
            entering: true,
            last_message: BarMessage::default(),
            last_dismiss_only: false,
            dismissed_failure: None,
        }
    }
}

fn should_show_save_bar(dirty: bool, saving: bool, saved_now: bool, has_failure: bool) -> bool {
    dirty || saving || saved_now || has_failure
}

fn sample_bar_progress(mem: &SaveBarMemory, now: Instant) -> (f32, bool) {
    let Some(started) = mem.anim_started_at else {
        return (mem.target_progress, false);
    };
    if mem.anim_duration.is_zero() {
        return (mem.target_progress, false);
    }
    let elapsed = now.saturating_duration_since(started);
    if elapsed >= mem.anim_duration {
        return (mem.target_progress, false);
    }
    let raw_t = (elapsed.as_secs_f32() / mem.anim_duration.as_secs_f32()).clamp(0.0, 1.0);
    let eased = if mem.entering {
        ease_out_quint(raw_t)
    } else {
        ease_in_quad(raw_t)
    };
    let value = mem.from_progress + (mem.target_progress - mem.from_progress) * eased;
    (value.clamp(0.0, 1.0), true)
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Floating bottom bar for pages with unsaved drafts (`settings`, `instance-settings`,
/// `instance` notes, `accounts` wardrobe). Place inside a `.relative()` container.
#[derive(IntoElement)]
pub struct SaveBar {
    id: ElementId,
    dirty: bool,
    saving: bool,
    just_saved: Option<bool>,
    blocked_reason: Option<SharedString>,
    failure: Option<(SharedString, SharedString)>,
    unsaved_label: Option<SharedString>,
    discard_label: Option<SharedString>,
    save_label: Option<SharedString>,
    save_hint: Option<SharedString>,
    extra_action: Option<(SharedString, ClickHandler)>,
    on_save: Option<ClickHandler>,
    on_discard: Option<ClickHandler>,
    on_dismiss_error: Option<ClickHandler>,
    style: StyleRefinement,
}

impl SaveBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            dirty: false,
            saving: false,
            just_saved: None,
            blocked_reason: None,
            failure: None,
            unsaved_label: None,
            discard_label: None,
            save_label: None,
            save_hint: None,
            extra_action: None,
            on_save: None,
            on_discard: None,
            on_dismiss_error: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }

    pub fn saving(mut self, saving: bool) -> Self {
        self.saving = saving;
        self
    }

    /// Optional explicit `"Saved"` flash state; when omitted, [`SaveBar`] automatically
    /// flashes `"Saved"` for `1.2s` whenever `saving` transitions `true -> false` with `!dirty` and no error.
    pub fn just_saved(mut self, just_saved: bool) -> Self {
        self.just_saved = Some(just_saved);
        self
    }

    pub fn blocked_reason(mut self, reason: Option<impl Into<SharedString>>) -> Self {
        self.blocked_reason = reason
            .map(Into::into)
            .filter(|s| !s.as_ref().trim().is_empty());
        self
    }

    pub fn error(
        mut self,
        title: impl Into<SharedString>,
        detail: Option<impl Into<SharedString>>,
    ) -> Self {
        self.failure = Some((
            title.into(),
            detail.map_or_else(SharedString::default, Into::into),
        ));
        self
    }

    pub fn failure(mut self, failure: Option<(SharedString, SharedString)>) -> Self {
        self.failure = failure;
        self
    }

    pub fn unsaved_label(mut self, label: impl Into<SharedString>) -> Self {
        self.unsaved_label = Some(label.into());
        self
    }

    pub fn discard_label(mut self, label: impl Into<SharedString>) -> Self {
        self.discard_label = Some(label.into());
        self
    }

    pub fn save_label(mut self, label: impl Into<SharedString>) -> Self {
        self.save_label = Some(label.into());
        self
    }

    pub fn save_hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.save_hint = Some(hint.into());
        self
    }

    pub fn on_save(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_save = Some(Rc::new(handler));
        self
    }

    pub fn on_discard(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_discard = Some(Rc::new(handler));
        self
    }

    pub fn extra_action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.extra_action = Some((label.into(), Rc::new(handler)));
        self
    }

    pub fn on_dismiss_error(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss_error = Some(Rc::new(handler));
        self
    }
}

impl Styled for SaveBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl SaveBar {
    fn needs_memory_update(
        &self,
        mem: &SaveBarMemory,
        active_failure: &Option<(SharedString, SharedString)>,
        motion_mode: Motion,
        now: Instant,
        desired_visible_state: Option<(&BarMessage, bool)>,
    ) -> bool {
        let clear_dismissed = mem.dismissed_failure.is_some()
            && (active_failure.is_none()
                || self.saving
                || mem.dismissed_failure.as_ref() != active_failure.as_ref());
        if clear_dismissed || mem.was_saving != self.saving {
            return true;
        }
        let has_failure = active_failure.is_some() && mem.dismissed_failure.is_none();
        if self.just_saved.is_none() {
            if self.dirty || self.saving || has_failure {
                if mem.auto_saved || mem._flash_task.is_some() {
                    return true;
                }
            } else if mem.was_saving && !self.saving && !self.dirty && !has_failure {
                return true;
            }
        }
        let saved_now = self.just_saved.unwrap_or(mem.auto_saved)
            && !self.dirty
            && !self.saving
            && !has_failure;
        let visible = should_show_save_bar(self.dirty, self.saving, saved_now, has_failure);
        if visible != mem.shown {
            return true;
        }
        if let Some((msg, dismiss_only)) = desired_visible_state
            && (*msg != mem.last_message || dismiss_only != mem.last_dismiss_only)
        {
            return true;
        }
        let (_, running) = sample_bar_progress(mem, now);
        (!running || motion_mode == Motion::Off)
            && (mem.anim_started_at.is_some()
                || (mem.from_progress - mem.target_progress).abs() > f32::EPSILON)
    }

    fn desired_visible_message(
        &self,
        saved_now: bool,
        has_failure: bool,
        active_failure: &Option<(SharedString, SharedString)>,
    ) -> BarMessage {
        if saved_now {
            BarMessage::Saved(SharedString::from(t!("save_bar.saved").into_owned()))
        } else if !self.saving
            && let Some(reason) = &self.blocked_reason
            && self.dirty
        {
            BarMessage::Trouble {
                title: SharedString::from(t!("save_bar.blocked").into_owned()),
                detail: reason.clone(),
            }
        } else if !self.saving
            && has_failure
            && let Some((title, detail)) = active_failure
        {
            BarMessage::Trouble {
                title: title.clone(),
                detail: detail.clone(),
            }
        } else {
            BarMessage::Unsaved(
                self.unsaved_label
                    .clone()
                    .unwrap_or_else(|| SharedString::from(t!("save_bar.unsaved").into_owned())),
            )
        }
    }
}

impl RenderOnce for SaveBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion_mode = neo_look::motion(cx);
        let now = Instant::now();
        let mem_entity = window.use_keyed_state((self.id.clone(), "mem"), cx, |_, _| {
            SaveBarMemory::default()
        });

        let view_id = window.current_view();
        let active_failure = self.failure.clone();

        // Fast read-only check so idle or unchanged frames never call `mem_entity.update`.
        let readonly_snapshot = {
            let mem = mem_entity.read(cx);
            let has_failure = active_failure.is_some() && mem.dismissed_failure.is_none();
            let saved_now = self.just_saved.unwrap_or(mem.auto_saved)
                && !self.dirty
                && !self.saving
                && !has_failure;
            let visible = should_show_save_bar(self.dirty, self.saving, saved_now, has_failure);
            let desired_visible = visible.then(|| {
                (
                    self.desired_visible_message(saved_now, has_failure, &active_failure),
                    !self.dirty && has_failure && !self.saving,
                )
            });
            if self.needs_memory_update(
                mem,
                &active_failure,
                motion_mode,
                now,
                desired_visible
                    .as_ref()
                    .map(|(msg, dismiss_only)| (msg, *dismiss_only)),
            ) {
                None
            } else {
                let (prog, running) = sample_bar_progress(mem, now);
                if prog <= 0.001 && !visible && !running {
                    return div()
                        .id(self.id)
                        .absolute()
                        .w(px(0.))
                        .h(px(0.))
                        .into_any_element();
                }
                let is_saved_msg = matches!(mem.last_message, BarMessage::Saved(_));
                let dismiss_only = if visible {
                    !self.dirty && has_failure && !self.saving
                } else {
                    mem.last_dismiss_only
                };
                Some((
                    prog,
                    running,
                    mem.last_message.clone(),
                    !visible,
                    is_saved_msg,
                    dismiss_only,
                ))
            }
        };

        // Update auto-saved flash & enter/exit transition state only when needed.
        let (progress, animating, active_message, is_leaving, show_saved, show_dismiss_only) =
            if let Some(snapshot) = readonly_snapshot {
                snapshot
            } else {
                mem_entity.update(cx, |mem, cx| {
                    if active_failure.is_none()
                        || self.saving
                        || mem.dismissed_failure.as_ref() != active_failure.as_ref()
                    {
                        mem.dismissed_failure = None;
                    }
                    let has_failure = active_failure.is_some() && mem.dismissed_failure.is_none();

                    let finished_clean_save =
                        mem.was_saving && !self.saving && !self.dirty && !has_failure;
                    mem.was_saving = self.saving;

                    if self.just_saved.is_none() {
                        if self.dirty || self.saving || has_failure {
                            mem.auto_saved = false;
                            mem._flash_task = None;
                        } else if finished_clean_save {
                            mem.auto_saved = true;
                            mem._flash_task = Some(cx.spawn(async move |this, cx| {
                                cx.background_executor().timer(SAVED_FLASH_DURATION).await;
                                this.update(cx, |m, cx| {
                                    m.auto_saved = false;
                                    m._flash_task = None;
                                    cx.notify();
                                    gpui_kit::App::notify(cx, view_id);
                                })
                                .ok();
                            }));
                        }
                    }

                    let saved_now = self.just_saved.unwrap_or(mem.auto_saved)
                        && !self.dirty
                        && !self.saving
                        && !has_failure;
                    let visible =
                        should_show_save_bar(self.dirty, self.saving, saved_now, has_failure);

                    if visible {
                        mem.last_message =
                            self.desired_visible_message(saved_now, has_failure, &active_failure);
                        mem.last_dismiss_only = !self.dirty && has_failure && !self.saving;
                    }

                    let (sampled_now, _) = sample_bar_progress(mem, now);
                    if visible != mem.shown {
                        mem.shown = visible;
                        mem.entering = visible;
                        mem.from_progress = sampled_now;
                        mem.target_progress = if visible { 1.0 } else { 0.0 };
                        let base_dur = if visible { BASE } else { FAST };
                        let travel = (mem.target_progress - sampled_now).abs();
                        mem.anim_duration = if motion_mode == Motion::Off || travel < 1e-4 {
                            Duration::ZERO
                        } else {
                            base_dur.mul_f32(travel.clamp(0.25, 1.0))
                        };
                        mem.anim_started_at = if mem.anim_duration.is_zero() {
                            None
                        } else {
                            Some(now)
                        };
                    } else if motion_mode == Motion::Off {
                        mem.anim_started_at = None;
                        mem.from_progress = mem.target_progress;
                    }

                    let (prog, running) = sample_bar_progress(mem, now);
                    if !running {
                        mem.anim_started_at = None;
                        mem.from_progress = mem.target_progress;
                    }
                    let is_saved_msg = matches!(mem.last_message, BarMessage::Saved(_));
                    let dismiss_only = if visible {
                        !self.dirty && has_failure && !self.saving
                    } else {
                        mem.last_dismiss_only
                    };
                    (
                        prog,
                        running,
                        mem.last_message.clone(),
                        !visible,
                        is_saved_msg,
                        dismiss_only,
                    )
                })
            };

        if animating {
            window.request_animation_frame();
        }

        // The bar's own focus, out of the Tab order, holds its buttons'. While
        // the focus is elsewhere the bar notes where; when the bar leaves
        // with the focus in it, taking its buttons, the focus goes back there,
        // such as to the field that was being edited.
        let card_focus = keyboard_focus(&ElementId::from((self.id.clone(), "focus")), window, cx)
            .0
            .tab_stop(false);
        let came_from = window
            .use_keyed_state((self.id.clone(), "came-from"), cx, |_, _| {
                Rc::new(RefCell::new(None::<WeakFocusHandle>))
            })
            .read(cx)
            .clone();
        if card_focus.contains_focused(window, cx) {
            let back = came_from
                .borrow()
                .as_ref()
                .and_then(WeakFocusHandle::upgrade);
            if let Some(back) = back.filter(|_| is_leaving) {
                window.defer(cx, move |window, cx| back.focus(window, cx));
            }
        } else if !is_leaving {
            *came_from.borrow_mut() = window.focused(cx).map(|focus| focus.downgrade());
        }

        if progress <= 0.001 && is_leaving && !animating {
            // Keep an out-of-flow inert keyed anchor so hidden state never adds a flex gap.
            return div()
                .id(self.id)
                .absolute()
                .w(px(0.))
                .h(px(0.))
                .into_any_element();
        }

        let theme = cx.theme();
        let (danger, quiet, primary, strong) = (
            theme.danger,
            theme.muted_foreground,
            theme.primary,
            theme.foreground,
        );

        // What the bar says, said again to a reader: a trouble as an alert,
        // anything else as the state of the page.
        let (role, message, more) = match &active_message {
            BarMessage::Unsaved(label) | BarMessage::Saved(label) => {
                (Role::Status, label.clone(), None)
            }
            BarMessage::Trouble { title, detail } => (
                Role::Alert,
                title.clone(),
                Some(detail.clone()).filter(|detail| !detail.as_ref().trim().is_empty()),
            ),
        };
        let said = h_flex().flex_1().min_w_0().items_center().gap_2();
        let said = match active_message {
            BarMessage::Saved(label) => said
                .font_weight(FontWeight::MEDIUM)
                .child(Icon::new(IconName::Check).size_4().flex_shrink_0().text_color(primary))
                .child(div().min_w_0().truncate().child(label)),
            BarMessage::Trouble { title, detail } => said
                .child(
                    Icon::new(IconName::CircleAlert)
                        .size_4()
                        .flex_shrink_0()
                        .text_color(danger),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(danger)
                        .child(title),
                )
                .when(!detail.as_ref().trim().is_empty(), |d| {
                    d.child(div().min_w_0().truncate().text_color(quiet).child(detail))
                }),
            BarMessage::Unsaved(label) => said
                .font_weight(FontWeight::MEDIUM)
                .child(
                    div()
                        .size(rems(0.375))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(strong.opacity(0.6)),
                )
                .child(div().min_w_0().truncate().child(label)),
        };

        let discard_label = self
            .discard_label
            .unwrap_or_else(|| SharedString::from(t!("save_bar.discard").into_owned()));
        let save_label = self
            .save_label
            .unwrap_or_else(|| SharedString::from(t!("save_bar.save").into_owned()));
        let save_hint = self
            .save_hint
            .unwrap_or_else(|| crate::with_shortcut(&save_label, "Ctrl+S"));

        let disable_actions = !self.dirty || self.saving || show_saved || is_leaving;
        let disable_save = disable_actions || self.blocked_reason.is_some();

        let discard_id = ElementId::from((self.id.clone(), "discard"));
        let save_id = ElementId::from((self.id.clone(), "save"));

        let mut discard_btn = Button::new(discard_id)
            .ghost()
            .small()
            .icon(IconName::Undo2)
            .label(discard_label)
            .disabled(disable_actions);
        if let Some(cb) = self.on_discard {
            discard_btn = discard_btn.on_click(move |ev, w, cx| cb(ev, w, cx));
        }

        let mut save_btn = Button::new(save_id)
            .primary()
            .small()
            .icon(IconName::Save)
            .label(save_label)
            .tooltip(save_hint)
            .loading(self.saving)
            .disabled(disable_save);
        if let Some(cb) = self.on_save {
            save_btn = save_btn.on_click(move |ev, w, cx| cb(ev, w, cx));
        }

        let extra_id = ElementId::from((self.id.clone(), "extra"));
        let dismiss_id = ElementId::from((self.id.clone(), "dismiss-error"));

        let extra_btn = self.extra_action.filter(|_| !disable_actions).map(|(lbl, cb)| {
            Button::new(extra_id)
                .ghost()
                .small()
                .icon(IconName::ArrowUpRight)
                .label(lbl)
                .on_click(move |ev, w, cx| cb(ev, w, cx))
        });

        let dismiss_btn = show_dismiss_only.then(|| {
            let dismiss_cb = self.on_dismiss_error;
            let mem_for_dismiss = mem_entity.clone();
            let failure_to_dismiss = active_failure.clone();
            Button::new(dismiss_id)
                .ghost()
                .small()
                .icon(IconName::X)
                .disabled(is_leaving)
                .tooltip(SharedString::from(t!("states.dismiss").into_owned()))
                .on_click(move |ev, w, cx| {
                    if let Some(cb) = &dismiss_cb {
                        cb(ev, w, cx);
                    } else {
                        mem_for_dismiss.update(cx, |mem, cx| {
                            mem.dismissed_failure = failure_to_dismiss.clone();
                            cx.notify();
                            gpui_kit::App::notify(cx, view_id);
                        });
                    }
                })
        });

        let mut card = floating(cx)
            .id((self.id.clone(), "card"))
            .role(role)
            .aria_label(message)
            .when_some(more, |card, more| card.aria_description(more))
            .test_support()
            .track_focus(&card_focus)
            // A press on the bar itself leaves the focus where it was.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .when(!is_leaving, |d| d.occlude())
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .max_w(rems(36.))
            .px_4()
            .py(rems(0.625))
            .gap_3()
            .text_size(BODY)
            .child(said)
            .child(
                h_flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .when(show_saved, |d| d.invisible())
                    .children(extra_btn)
                    .when(dismiss_btn.is_some(), |d| d.children(dismiss_btn))
                    .when(!show_dismiss_only, |d| d.child(discard_btn).child(save_btn)),
            );
        card.style().refine(&self.style);

        let slide_y = if motion_mode == Motion::Full {
            px((1.0 - progress) * SLIDE_OFFSET_PX)
        } else {
            px(0.)
        };

        SaveBarPositioner {
            id: self.id,
            slide_y,
            child: Some(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_3()
                    .px_6()
                    .flex()
                    .justify_center()
                    .when(progress < 0.999, |d| d.opacity(progress))
                    .child(card)
                    .into_any_element(),
            ),
        }
        .into_any_element()
    }
}

struct SaveBarPositioner {
    id: ElementId,
    slide_y: Pixels,
    child: Option<AnyElement>,
}

impl Element for SaveBarPositioner {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout_id = match self.child.as_mut() {
            Some(child) => child.request_layout(window, cx),
            None => window.request_layout(Style::default(), None, cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let dy = self.slide_y;
        if let Some(child) = self.child.as_mut() {
            window.with_element_offset(point(px(0.), dy), |window| {
                child.prepaint(window, cx);
            });
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = self.child.as_mut() {
            child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn save_bar_progress_interpolates_enter_and_exit_cleanly() {
        let start = Instant::now();
        let mut mem = SaveBarMemory {
            shown: true,
            from_progress: 0.0,
            target_progress: 1.0,
            anim_started_at: Some(start),
            anim_duration: BASE,
            entering: true,
            ..SaveBarMemory::default()
        };
        let (mid, running) = sample_bar_progress(&mem, start + Duration::from_millis(90));
        assert!(running);
        assert!(mid > 0.8, "quintic ease-out moves briskly at 50% time: {mid}");

        let (done, running_end) = sample_bar_progress(&mem, start + BASE);
        assert!(!running_end);
        assert!((done - 1.0).abs() < 1e-4);

        // Trigger exit from 1.0 -> 0.0 over FAST (120ms)
        mem.shown = false;
        mem.entering = false;
        mem.from_progress = 1.0;
        mem.target_progress = 0.0;
        mem.anim_started_at = Some(start);
        mem.anim_duration = FAST;
        let (exit_mid, exit_running) = sample_bar_progress(&mem, start + Duration::from_millis(60));
        assert!(exit_running);
        assert!(exit_mid > 0.0 && exit_mid < 1.0);
        let (exit_done, exit_end) = sample_bar_progress(&mem, start + FAST);
        assert!(!exit_end);
        assert!(exit_done.abs() < 1e-4);

        // Rapid mid-flight toggle: enter -> reverse at 40ms -> re-enter smoothly without jump
        mem.shown = true;
        mem.entering = true;
        mem.from_progress = 0.0;
        mem.target_progress = 1.0;
        mem.anim_started_at = Some(start);
        mem.anim_duration = BASE;
        let (at_40ms, running_40) = sample_bar_progress(&mem, start + Duration::from_millis(40));
        assert!(running_40 && at_40ms > 0.2 && at_40ms < 0.95);

        mem.shown = false;
        mem.entering = false;
        mem.from_progress = at_40ms;
        mem.target_progress = 0.0;
        mem.anim_started_at = Some(start + Duration::from_millis(40));
        mem.anim_duration = FAST.mul_f32(at_40ms.clamp(0.25, 1.0));
        let (rev_0, _) = sample_bar_progress(&mem, start + Duration::from_millis(40));
        assert!(
            (rev_0 - at_40ms).abs() < 1e-4,
            "reversal must start seamlessly from current progress without flash"
        );
    }

    #[::core::prelude::v1::test]
    fn save_bar_stays_visible_when_failure_present_on_clean_form() {
        assert!(!should_show_save_bar(false, false, false, false));
        assert!(should_show_save_bar(true, false, false, false));
        assert!(should_show_save_bar(false, true, false, false));
        assert!(should_show_save_bar(false, false, true, false));
        assert!(
            should_show_save_bar(false, false, false, true),
            "validation/save failures must keep SaveBar visible even on clean forms"
        );
    }

    #[::core::prelude::v1::test]
    fn save_bar_skips_entity_update_when_idle_or_unchanged() {
        let now = Instant::now();
        let idle = SaveBarMemory::default();
        let clean_bar = SaveBar::new("test-save-bar");
        assert!(
            !clean_bar.needs_memory_update(&idle, &None, Motion::Full, now, None),
            "hidden idle SaveBar must not trigger per-frame entity.update"
        );

        let unsaved_msg = BarMessage::Unsaved("Unsaved".into());
        let dirty_bar = SaveBar::new("test-save-bar").dirty(true);
        let visible_mem = SaveBarMemory {
            shown: true,
            from_progress: 1.0,
            target_progress: 1.0,
            last_message: unsaved_msg.clone(),
            ..SaveBarMemory::default()
        };
        assert!(
            !dirty_bar.needs_memory_update(
                &visible_mem,
                &None,
                Motion::Full,
                now,
                Some((&unsaved_msg, false)),
            ),
            "steady-state visible SaveBar with identical message must not trigger entity.update"
        );
        assert!(
            dirty_bar.needs_memory_update(
                &idle,
                &None,
                Motion::Full,
                now,
                Some((&unsaved_msg, false)),
            ),
            "visibility transition must trigger entity.update"
        );
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, ElementId, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::SaveBar;

    struct Bars;

    impl Render for Bars {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .child(
                    div().relative().w_1_2().h_full().child(
                        SaveBar::new("unsaved")
                            .dirty(true)
                            .unsaved_label("有 2 项改动"),
                    ),
                )
                .child(
                    div().relative().w_1_2().h_full().child(
                        SaveBar::new("failed")
                            .dirty(true)
                            .error("保存失败", Some("磁盘已满")),
                    ),
                )
        }
    }

    fn card(bar: &'static str) -> ElementId {
        ElementId::from((ElementId::from(bar), "card"))
    }

    #[gpui_kit::test]
    async fn the_bar_says_what_it_shows(cx: &mut TestAppContext) {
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
                            size(px(1200.), px(240.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Bars),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            // The first frame settles where the bar stands; the next draws it.
            window.render_frame(cx);
            window.render_frame(cx);
            let unsaved = window.find(card("unsaved"));
            assert_eq!(unsaved.role(), Some(Role::Status));
            assert_eq!(unsaved.label(), Some("有 2 项改动"));
            let failed = window.find(card("failed"));
            assert_eq!(failed.role(), Some(Role::Alert));
            assert_eq!(failed.label(), Some("保存失败"));
            assert_eq!(failed.description(), Some("磁盘已满"));
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod focus {
    use gpui_kit::test::{TestSupportExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, FocusHandle, InteractiveElement, IntoElement,
        ParentElement, Render, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div,
        px, size,
    };
    use neo_look::{Look, Motion};

    use super::SaveBar;

    /// A field being edited, and the bar that saves it.
    struct Form {
        field: FocusHandle,
        dirty: bool,
    }

    impl Render for Form {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .id("field")
                        .track_focus(&self.field)
                        .test_support()
                        .size_8(),
                )
                .child(SaveBar::new("bar").dirty(self.dirty).on_save(cx.listener(
                    |this, _, _, cx| {
                        this.dirty = false;
                        cx.notify();
                    },
                )))
        }
    }

    fn frames(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
        }
    }

    #[gpui_kit::test]
    async fn saving_from_the_bar_gives_the_focus_back_to_where_it_was(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, form) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(800.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|cx| Form {
                            field: cx.focus_handle(),
                            dirty: true,
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        frames(window, cx);
        let save = gpui_kit::ElementId::from((gpui_kit::ElementId::from("bar"), "save"));
        cx.update_window(window, |_, window, cx| {
            let field = form.read(cx).field.clone();
            window.focus(&field, cx);
        })
        .expect("window is open");
        frames(window, cx);
        // The field is no tab stop: Tab goes on to the bar's buttons.
        for _ in 0..4 {
            let at_save = cx
                .update_window(window, |_, window, _| {
                    window.find(save.clone()).focused() == Some(true)
                })
                .expect("window is open");
            if at_save {
                break;
            }
            cx.update_window(window, |_, window, cx| window.press("tab", cx))
                .expect("window is open");
            frames(window, cx);
        }
        cx.update_window(window, |_, window, cx| {
            assert_eq!(window.find(save.clone()).focused(), Some(true));
            window.press("enter", cx);
        })
        .expect("window is open");
        frames(window, cx);
        cx.update_window(window, |_, window, cx| {
            assert!(!form.read(cx).dirty, "it saved");
            assert!(window.try_find(save.clone()).is_none(), "and the bar left");
            assert!(
                form.read(cx).field.is_focused(window),
                "the field has the focus back"
            );
        })
        .expect("window is open");
    }
}
