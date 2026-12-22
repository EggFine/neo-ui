// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The circular reveal a window plays when its look changes: the window as it
//! was stays underneath, and the new look opens over it in a circle growing
//! from where the change was asked for, over [`THEME_REVEAL`].
//!
//! The view keeps one [`ThemeReveal`]. To change the look it captures the
//! window first (`neo_desktop::still::of_window`) when [`reveal_should_run`]
//! says so, chooses the new look, and hands the capture to
//! [`ThemeReveal::begin`]. Each frame it calls [`ThemeReveal::finish_if_done`]
//! and draws its interface through [`ThemeReveal::render`].
//!
//! On Windows with a Mica, Mica Alt or Acrylic backdrop the view also holds
//! back its backdrop sync on the reveal's first frame
//! ([`ThemeReveal::holds_backdrop_sync`]), so that frame presents the old,
//! opaque window before Windows tints the glass behind it, and eases its
//! surfaces back to their translucency afterwards ([`ThemeReveal::settle`],
//! [`reveal_backdrop_alpha`]).

use std::time::{Duration, Instant};

use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{Look, Motion, ease_out_quint};

/// How long the circle takes to cover the window.
pub const THEME_REVEAL: Duration = Duration::from_millis(420);

/// How long a native backdrop takes to ease back to its translucency after a
/// reveal.
pub const BACKDROP_SETTLE: Duration = Duration::from_millis(160);

/// Where the circle opens from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RevealOrigin {
    /// The point that was clicked (a theme card, the light and dark toggle).
    From(Point<Pixels>),
    /// Near the top right corner: for a change from the keyboard or a menu.
    FromCorner,
    /// No reveal: the new look shows at once.
    None,
}

impl RevealOrigin {
    /// From the point `at` when there is one, else from the corner.
    pub fn from_point(at: Option<Point<Pixels>>) -> Self {
        at.map_or(Self::FromCorner, Self::From)
    }

    /// From where `click` landed: the theme card or the toggle that was
    /// clicked. A press from the keyboard has nowhere it landed, so it
    /// opens from the corner.
    pub fn from_click(click: &ClickEvent) -> Self {
        if click.is_keyboard() {
            Self::FromCorner
        } else {
            Self::From(click.position())
        }
    }

    /// From where the pointer is, for a change that was not a click on the
    /// thing itself, such as a pick from a menu. From the corner when the
    /// keyboard made the change (the pointer is wherever it was last left)
    /// or the pointer is not over the window.
    pub fn from_pointer(window: &Window) -> Self {
        if window.last_input_was_keyboard() {
            return Self::FromCorner;
        }
        let at = window.mouse_position();
        let viewport = window.viewport_size();
        // A window the pointer has not yet been over says (0, 0).
        let over = at.x >= px(0.)
            && at.y >= px(0.)
            && at.x <= viewport.width
            && at.y <= viewport.height
            && (at.x > px(0.) || at.y > px(0.));
        if over {
            Self::From(at)
        } else {
            Self::FromCorner
        }
    }

    /// The point it opens from, when it is one.
    pub(crate) fn point(self) -> Option<Point<Pixels>> {
        match self {
            Self::From(at) => Some(at),
            Self::FromCorner | Self::None => None,
        }
    }
}

/// Whether changing from `was` to `next` plays the reveal: only under full
/// motion, with somewhere to open from, and for a change of theme (light or
/// dark, accent, tone, corners or typeface). A change of size, density or
/// motion alone does not.
pub fn reveal_should_run(was: &Look, next: &Look, origin: RevealOrigin, motion: Motion) -> bool {
    next != was && origin != RevealOrigin::None && motion == Motion::Full && !next.same_theme(was)
}

/// The centre of the circle for `origin`, kept inside the window.
pub(crate) fn centre_for(
    origin: RevealOrigin,
    viewport: Size<Pixels>,
    rem: Pixels,
) -> Option<Point<Pixels>> {
    let raw = match origin {
        RevealOrigin::From(at) => at,
        RevealOrigin::FromCorner => point(viewport.width - rem * 6., rem),
        RevealOrigin::None => return None,
    };
    let max_x = viewport.width.max(px(0.));
    let max_y = viewport.height.max(px(0.));
    Some(point(
        raw.x.clamp(px(0.), max_x),
        raw.y.clamp(px(0.), max_y),
    ))
}

/// The square the circle fills at `progress` (`0..=1`, eased out): at `1`
/// it reaches every corner of the window.
pub(crate) fn clip_bounds(
    centre: Point<Pixels>,
    viewport: Size<Pixels>,
    progress: f32,
) -> Bounds<Pixels> {
    let eased = ease_out_quint(progress.clamp(0., 1.));
    let reach = |edge: Pixels, from: Pixels| (edge - from).abs().max(from.abs()) / px(1.);
    let across = reach(viewport.width, centre.x);
    let down = reach(viewport.height, centre.y);
    let radius = px((across * across + down * down).sqrt() * eased);
    Bounds::new(
        point(centre.x - radius, centre.y - radius),
        size(radius * 2., radius * 2.),
    )
}

/// How opaque a surface over a native backdrop is: its own `target_alpha`
/// at rest, fully opaque while the reveal runs (so the glass never shows
/// through the old window), and easing from opaque back to `target_alpha`
/// while the backdrop settles.
pub fn reveal_backdrop_alpha(
    target_alpha: f32,
    revealing: bool,
    settle_progress: Option<f32>,
) -> f32 {
    let target = target_alpha.clamp(0.0, 1.0);
    if revealing {
        return 1.0;
    }
    if let Some(progress) = settle_progress {
        let t = ease_out_quint(progress.clamp(0.0, 1.0));
        return (1.0 + (target - 1.0) * t).clamp(0.0, 1.0);
    }
    target
}

/// The centre of the circle for `origin`, kept inside the window.
#[deprecated(
    since = "0.2.0",
    note = "neo-ui's own helper: it leaves the API in 0.3"
)]
pub fn reveal_centre(
    origin: RevealOrigin,
    viewport: Size<Pixels>,
    rem: Pixels,
) -> Option<Point<Pixels>> {
    centre_for(origin, viewport, rem)
}

/// The square the circle fills at `progress`.
#[deprecated(
    since = "0.2.0",
    note = "neo-ui's own helper: it leaves the API in 0.3"
)]
pub fn reveal_clip_bounds(
    centre: Point<Pixels>,
    viewport: Size<Pixels>,
    progress: f32,
) -> Bounds<Pixels> {
    clip_bounds(centre, viewport, progress)
}

struct Active {
    still: DynamicTexture,
    old_background: Hsla,
    centre: Point<Pixels>,
    started: Instant,
    /// Frames drawn so far, up to one: the first holds back the backdrop sync.
    painted_frames: u8,
}

/// One window's reveal, running or not, and the backdrop settle after it.
pub struct ThemeReveal {
    active: Option<Active>,
    lasts: Duration,
    settle_started: Option<Instant>,
}

impl Default for ThemeReveal {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeReveal {
    pub fn new() -> Self {
        Self {
            active: None,
            lasts: THEME_REVEAL,
            settle_started: None,
        }
    }

    /// The reveal takes `lasts` instead of [`THEME_REVEAL`] (to watch it
    /// slowly while working on it).
    pub fn lasting(mut self, lasts: Duration) -> Self {
        self.lasts = lasts;
        self
    }

    pub fn lasts(&self) -> Duration {
        self.lasts
    }

    pub fn is_active(&self) -> bool {
        self.active.is_some()
    }

    /// The colour the window was filled with before the change: what the
    /// root should be filled with while the reveal runs.
    pub fn old_background(&self) -> Option<Hsla> {
        self.active.as_ref().map(|active| active.old_background)
    }

    /// Starts the circle from `origin` over `still`, the window as it looked
    /// before the change, filled with `old_background` where it was
    /// transparent. A reveal already running gives way to it, and so does a
    /// backdrop settle. With nowhere to open from the still is released at
    /// once. Returns whether a reveal started.
    pub fn begin(
        &mut self,
        still: DynamicTexture,
        old_background: Hsla,
        origin: RevealOrigin,
        window: &mut Window,
    ) -> bool {
        self.clear(window);
        let Some(centre) = centre_for(origin, window.viewport_size(), window.rem_size()) else {
            window.remove_dynamic_texture(still);
            return false;
        };
        self.active = Some(Active {
            still,
            old_background,
            centre,
            started: Instant::now(),
            painted_frames: 0,
        });
        true
    }

    /// Drops a running reveal and its still, and any settle.
    pub fn clear(&mut self, window: &mut Window) {
        self.settle_started = None;
        if let Some(active) = self.active.take() {
            window.remove_dynamic_texture(active.still);
        }
    }

    /// Ends a reveal that has run its course, then starts the backdrop
    /// settle if `settle_after`. Returns whether it ended in this call.
    pub fn finish_if_done(&mut self, settle_after: bool, window: &mut Window) -> bool {
        let done = self
            .active
            .as_ref()
            .is_some_and(|active| active.started.elapsed() >= self.lasts);
        if done {
            self.clear(window);
            if settle_after {
                self.settle_started = Some(Instant::now());
            }
        }
        done
    }

    /// True on the reveal's first frame only: the view should not sync its
    /// native backdrop on that frame, so the opaque old window is presented
    /// before Windows tints the glass behind it.
    pub fn holds_backdrop_sync(&mut self) -> bool {
        match self.active.as_mut() {
            Some(active) if active.painted_frames == 0 => {
                active.painted_frames = 1;
                true
            }
            _ => false,
        }
    }

    /// How far the backdrop settle has come (`0..1`), or `None` when it is
    /// not settling. Read-only: [`Self::settle`] moves it along.
    pub fn settle_progress(&self) -> Option<f32> {
        if self.active.is_some() {
            return None;
        }
        let started = self.settle_started?;
        let progress =
            started.elapsed().as_secs_f32() / BACKDROP_SETTLE.as_secs_f32().max(f32::EPSILON);
        (progress < 1.0).then(|| progress.clamp(0.0, 1.0))
    }

    /// Moves the settle along: requests the next frame while it runs, and
    /// ends it when it is done or when the window no longer has a native
    /// backdrop (`native_backdrop`). Returns its progress, as
    /// [`Self::settle_progress`]. Call it from the view's `render`: a frame
    /// is asked for by the view being drawn, and a click or a key handler
    /// has none, so asking from one panics.
    pub fn settle(&mut self, native_backdrop: bool, window: &mut Window) -> Option<f32> {
        if !native_backdrop {
            self.settle_started = None;
            return None;
        }
        match self.settle_progress() {
            Some(progress) => {
                window.request_animation_frame();
                Some(progress)
            }
            None => {
                if self.active.is_none() {
                    self.settle_started = None;
                }
                None
            }
        }
    }

    /// The window's content for this frame: `body` as it is, or while the
    /// reveal runs, the old still underneath and `body` clipped to the growing
    /// circle (requesting the next frame, so call it from the view's
    /// `render`, as [`Self::settle`]). Fills its parent, which should be
    /// `relative` and filled with [`Self::old_background`] during the reveal.
    pub fn render(&self, body: impl IntoElement, window: &mut Window) -> Div {
        let viewport = window.viewport_size();
        let (opening, still) = match &self.active {
            Some(active) => {
                let progress = (active.started.elapsed().as_secs_f32()
                    / self.lasts.as_secs_f32().max(f32::EPSILON))
                .min(1.);
                window.request_animation_frame();
                (
                    Some(clip_bounds(active.centre, viewport, progress)),
                    Some(active.still),
                )
            }
            None => (None, None),
        };
        let clip = opening.unwrap_or_else(|| Bounds::new(point(px(0.), px(0.)), viewport));
        div()
            .absolute()
            .inset_0()
            .size_full()
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if let Some(still) = still {
                            window.paint_dynamic_texture(bounds, still).ok();
                        }
                    },
                )
                .absolute()
                .inset_0()
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .left(clip.origin.x)
                    .top(clip.origin.y)
                    .w(clip.size.width)
                    .h(clip.size.height)
                    .overflow_hidden()
                    .when(opening.is_some(), |circle| circle.rounded_full())
                    .child(
                        div()
                            .absolute()
                            .left(-clip.origin.x)
                            .top(-clip.origin.y)
                            .w(viewport.width)
                            .h(viewport.height)
                            .child(body),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use neo_look::{
        Accent, BackdropKind, Mode, Roundness, Scale, Tone, backdrop_chrome_alpha,
        backdrop_page_alpha,
    };

    use super::*;

    #[::core::prelude::v1::test]
    fn runs_for_a_change_of_theme_under_full_motion_only() {
        let base = Look::default()
            .with_mode(Mode::Light)
            .with_accent(Accent::Neo);
        let click = RevealOrigin::From(point(px(240.), px(180.)));

        assert!(reveal_should_run(
            &base,
            &base.clone().with_mode(Mode::Dark),
            click,
            Motion::Full
        ));
        assert!(reveal_should_run(
            &base,
            &base.clone().with_accent(Accent::Sky),
            RevealOrigin::FromCorner,
            Motion::Full
        ));
        let rounder = base.clone().with_roundness(Roundness::Round);
        assert!(reveal_should_run(&base, &rounder, click, Motion::Full));

        assert!(!reveal_should_run(&base, &base, click, Motion::Full));
        let dark = base.clone().with_mode(Mode::Dark);
        assert!(!reveal_should_run(&base, &dark, click, Motion::Reduced));
        assert!(!reveal_should_run(&base, &dark, click, Motion::Off));
        assert!(!reveal_should_run(
            &base,
            &dark,
            RevealOrigin::None,
            Motion::Full
        ));
        let larger = base.clone().with_scale(Scale::Large);
        assert!(!reveal_should_run(&base, &larger, click, Motion::Full));
    }

    #[::core::prelude::v1::test]
    fn the_centre_stays_inside_the_window_and_none_has_no_centre() {
        let viewport = size(px(1200.), px(800.));
        let rem = px(16.);
        assert_eq!(
            centre_for(
                RevealOrigin::From(point(px(1500.), px(-20.))),
                viewport,
                rem
            ),
            Some(point(px(1200.), px(0.)))
        );
        assert_eq!(
            centre_for(RevealOrigin::FromCorner, viewport, rem),
            Some(point(px(1104.), px(16.)))
        );
        assert_eq!(centre_for(RevealOrigin::None, viewport, rem), None);
        assert_eq!(RevealOrigin::from_point(None), RevealOrigin::FromCorner);
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn the_0_1_geometry_functions_forward() {
        let viewport = size(px(1200.), px(800.));
        let (rem, origin) = (px(16.), RevealOrigin::FromCorner);
        assert_eq!(
            reveal_centre(origin, viewport, rem),
            centre_for(origin, viewport, rem)
        );
        let centre = point(px(300.), px(200.));
        assert_eq!(
            reveal_clip_bounds(centre, viewport, 0.5),
            clip_bounds(centre, viewport, 0.5)
        );
    }

    #[::core::prelude::v1::test]
    fn the_circle_starts_empty_and_ends_past_every_corner() {
        let viewport = size(px(1320.), px(840.));
        let centre = point(px(300.), px(200.));
        let start = clip_bounds(centre, viewport, 0.0);
        assert_eq!(start.size, size(px(0.), px(0.)));
        let end = clip_bounds(centre, viewport, 1.0);
        assert!(end.origin.x <= px(0.) && end.origin.y <= px(0.));
        assert!(end.origin.x + end.size.width >= viewport.width);
        assert!(end.origin.y + end.size.height >= viewport.height);
    }

    #[::core::prelude::v1::test]
    fn backdrop_alpha_hands_over_from_the_reveal_without_a_jump() {
        for kind in [
            BackdropKind::Mica,
            BackdropKind::MicaAlt,
            BackdropKind::Acrylic,
        ] {
            for tone in [Tone::Auto, Tone::Neutral, Tone::Warm, Tone::Navy] {
                for mode in [Mode::Light, Mode::Dark, Mode::Black] {
                    for strength in [10u8, 40, 80] {
                        for target in [
                            backdrop_chrome_alpha(kind, strength, tone, mode),
                            backdrop_page_alpha(kind, strength, tone, mode),
                        ] {
                            let during = reveal_backdrop_alpha(target, true, None);
                            let start = reveal_backdrop_alpha(target, false, Some(0.0));
                            let quarter = reveal_backdrop_alpha(target, false, Some(0.25));
                            let end = reveal_backdrop_alpha(target, false, Some(1.0));
                            assert!((during - 1.0).abs() < 1e-5);
                            assert!((start - during).abs() < 1e-5);
                            assert!(quarter <= start && quarter >= end);
                            assert!((end - target).abs() < 1e-5);
                            assert!(
                                (reveal_backdrop_alpha(target, false, None) - target).abs() < 1e-5
                            );
                        }
                    }
                }
            }
        }
    }

    #[::core::prelude::v1::test]
    fn an_idle_reveal_holds_nothing_back_and_has_no_settle() {
        let mut reveal = ThemeReveal::new();
        assert!(!reveal.is_active());
        assert!(!reveal.holds_backdrop_sync());
        assert_eq!(reveal.settle_progress(), None);
        assert_eq!(reveal.old_background(), None);
        assert_eq!(
            ThemeReveal::new().lasting(Duration::from_secs(3)).lasts(),
            Duration::from_secs(3)
        );
    }

    #[::core::prelude::v1::test]
    fn a_click_opens_it_where_it_landed_and_a_key_from_the_corner() {
        let at = point(px(320.), px(48.));
        let mouse = ClickEvent::Mouse(MouseClickEvent {
            down: MouseDownEvent {
                position: at,
                ..Default::default()
            },
            up: MouseUpEvent {
                position: at,
                ..Default::default()
            },
        });
        assert_eq!(RevealOrigin::from_click(&mouse), RevealOrigin::From(at));
        let key = ClickEvent::Keyboard(KeyboardClickEvent {
            bounds: Bounds::new(at, size(px(40.), px(20.))),
            ..Default::default()
        });
        assert_eq!(RevealOrigin::from_click(&key), RevealOrigin::FromCorner);
        // What `click_reveal_origin` gives is its point.
        assert_eq!(RevealOrigin::from_click(&mouse).point(), Some(at));
        assert_eq!(RevealOrigin::from_click(&key).point(), None);
    }
}

// Kept apart from `tests`, whose glob import brings GPUI's `test` attribute.
#[cfg(test)]
mod pointer {
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, Modifiers, Render, Styled, TestAppContext,
        VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size,
    };

    use super::RevealOrigin;

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full()
        }
    }

    #[gpui_kit::test]
    async fn the_pointer_is_where_it_opens_until_the_keyboard_moves(cx: &mut TestAppContext) {
        cx.update(gpui_kit::init);
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(400.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page),
                )
            })
            .await
            .expect("open test window");
        let mut visual = VisualTestContext::from_window(window, cx);
        let origin = |visual: &mut VisualTestContext| {
            visual.update(|window, _| RevealOrigin::from_pointer(window))
        };
        // Not yet over the window.
        assert_eq!(origin(&mut visual), RevealOrigin::FromCorner);

        let at = point(px(120.), px(80.));
        visual.simulate_mouse_move(at, None, Modifiers::default());
        assert_eq!(origin(&mut visual), RevealOrigin::From(at));

        visual.simulate_keystrokes("a");
        assert_eq!(origin(&mut visual), RevealOrigin::FromCorner);
    }
}
