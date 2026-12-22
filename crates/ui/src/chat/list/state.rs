// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a conversation's list keeps from frame to frame: [`ChatListState`],
//! which messages it holds, where it is scrolled to, and whether it follows
//! the newest.

use std::ops::Range;
use std::time::Instant;

use gpui_kit::{
    App, Context, ElementId, FollowMode, ListAlignment, ListOffset, ListState, Pixels, WeakEntity,
    point, px,
};
use neo_look::{Motion, SLOW, ease_out_quint};

/// How far beyond the view, above and below, the list measures messages
/// before they come into it, so that they do not pop in as it scrolls. A
/// cost, not a look: it is not one of neo-look's sizes.
const OVERDRAW: Pixels = px(400.);

/// How tall a message is taken to be until it is drawn, in rems: about a
/// short question with its header. The scrollbar is sized from it until the
/// messages are measured.
pub(super) const GUESS: f32 = 5.;

/// How long the jump to the newest message glides for.
const GLIDE: std::time::Duration = SLOW;

/// At most how many views' worth of the conversation the jump glides over;
/// from further up it leaps to there first.
const GLIDE_VIEWS: f32 = 2.;

/// A conversation's list, as the app keeps it: how many messages it has, where
/// it is scrolled to, and whether it follows the newest one.
///
/// The app holds it in an entity, beside its messages, and tells it when they
/// change: [`push`](Self::push) for a message added at the end (the person's
/// words, a new reply), [`prepend`](Self::prepend) for older ones loaded at the
/// start, [`splice`](Self::splice) for any other change, [`reset`](Self::reset)
/// for another conversation. A message that grows as it is written, such as a
/// streaming reply, needs no call: the list measures the messages it shows
/// every time it draws them.
///
/// ```ignore
/// let list = cx.new(|cx| ChatListState::new(messages.len(), cx));
/// // A message comes:
/// messages.push(message);
/// list.update(cx, |list, cx| list.push(1, cx));
/// ```
///
/// It starts at the newest message and follows the conversation as it grows:
/// a new message, or a reply growing at the end, keeps the end in view. Once
/// the person scrolls up it stays where they are, whatever comes below, until
/// they come back to the end ([`scroll_to_end`](Self::scroll_to_end), the jump
/// button, End, or scrolling down to it).
pub struct ChatListState {
    list: ListState,
    /// One key for each message, the same however many come before it: the
    /// rows' element ids, so that what a message keeps from frame to frame
    /// (the focus in its buttons, what it has told a screen reader) stays with
    /// it when older messages come in above it.
    keys: Vec<u64>,
    next_key: u64,
    /// Whether the height guess has been given to the list: it is in rems, so
    /// it waits for the first frame.
    guessed: bool,
    /// Whether the view is away from the end, as the last frame left it.
    away: bool,
    /// Whether the top of the view is within a view's height of the first
    /// message, as the last frame left it.
    near_top: bool,
    /// Whether reaching the top is news: it has not been told since the view
    /// last went away from the top, or since older messages came.
    top_armed: bool,
    /// How many messages came while the view was away from the end.
    unseen: usize,
    /// The first message drawn for the first time as news: a message before it
    /// was there when the list was first drawn, or came in above, or has been
    /// drawn already, and tells a screen reader nothing as it comes into view.
    news_from: usize,
    glide: Option<Glide>,
}

/// The jump to the newest message, under way.
#[derive(Clone, Copy)]
struct Glide {
    /// How far down the conversation it set out from.
    from: Pixels,
    started: Instant,
}

/// What a step of the keyboard asks of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Step {
    /// Down by this much (up when it is less than nothing).
    By(Pixels),
    /// Down, or up, a view's height less `overlap`, which stays in sight.
    Page {
        down: bool,
        overlap: Pixels,
    },
    Top,
    End,
}

impl ChatListState {
    /// A conversation of `count` messages, shown from its newest and
    /// following it.
    pub fn new(count: usize, cx: &mut Context<Self>) -> Self {
        let list = ListState::new(count, ListAlignment::Top, OVERDRAW);
        list.set_follow_mode(FollowMode::Tail);
        let this = cx.weak_entity();
        list.set_scroll_handler(move |_, _, cx| {
            // The list is still borrowed: look at it once it is let go.
            let this = this.clone();
            cx.defer(move |cx| Self::scrolled(&this, cx));
        });
        Self {
            list,
            keys: (0..count as u64).collect(),
            next_key: count as u64,
            guessed: false,
            away: false,
            near_top: false,
            top_armed: true,
            unseen: 0,
            news_from: count,
            glide: None,
        }
    }

    /// How many messages it has.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Whether it has none.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Says that `count` messages were added at the end. While it follows the
    /// conversation the newest stays in view; while the person reads further
    /// up they stay where they are, and the jump button counts the new ones.
    pub fn push(&mut self, count: usize, cx: &mut Context<Self>) {
        if count == 0 {
            return;
        }
        let len = self.len();
        if self.away && self.glide.is_none() {
            self.unseen += count;
        }
        let keys = self.new_keys(count);
        self.keys.extend(keys);
        self.list.splice(len..len, count);
        cx.notify();
    }

    /// Says that `count` older messages were added at the start, such as a
    /// page of history loaded from [`ChatList::on_reach_top`]. The message
    /// being read stays where it is on the screen.
    ///
    /// [`ChatList::on_reach_top`]: super::ChatList::on_reach_top
    pub fn prepend(&mut self, count: usize, cx: &mut Context<Self>) {
        if count == 0 {
            return;
        }
        let keys = self.new_keys(count);
        self.keys.splice(0..0, keys);
        self.list.splice(0..0, count);
        self.news_from += count;
        // The app has answered: if the top is still near, it is news again.
        self.top_armed = true;
        cx.notify();
    }

    /// Says that the messages in `range` were replaced by `count` others: a
    /// message taken out, a question edited and the replies after it asked
    /// again. A range past the end is cut back to it.
    pub fn splice(&mut self, range: Range<usize>, count: usize, cx: &mut Context<Self>) {
        let len = self.len();
        let end = range.end.min(len);
        let start = range.start.min(end);
        let keys = self.new_keys(count);
        self.keys.splice(start..end, keys);
        self.list.splice(start..end, count);
        if start < self.news_from {
            self.news_from = if end >= len {
                // New messages at the end are news, as pushed ones are.
                start
            } else {
                self.news_from - (end - start) + count
            };
        }
        cx.notify();
    }

    /// Says that it now shows another conversation, of `count` messages:
    /// from its newest, following it.
    pub fn reset(&mut self, count: usize, cx: &mut Context<Self>) {
        self.keys = self.new_keys(count).collect();
        self.list.reset(count);
        self.list.set_follow_mode(FollowMode::Tail);
        self.away = false;
        self.near_top = false;
        self.top_armed = true;
        self.unseen = 0;
        self.news_from = count;
        self.glide = None;
        cx.notify();
    }

    /// Says that message `ix` may have changed height while it was out of
    /// view, such as an old message edited, so that the scrollbar's length
    /// is right before it is drawn again. A message in view needs no call:
    /// the list measures every message it draws, each time it draws it.
    pub fn remeasure(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix < self.len() {
            self.list.remeasure_items(ix..ix + 1);
            cx.notify();
        }
    }

    /// Scrolls to the newest message, at once, and follows the conversation
    /// again.
    pub fn scroll_to_end(&mut self, cx: &mut Context<Self>) {
        self.glide = None;
        self.list.set_follow_mode(FollowMode::Tail);
        self.came_back();
        cx.notify();
    }

    /// Scrolls so that message `ix` starts at the top of the view, and stops
    /// following the conversation. Past the last message, it scrolls to the
    /// end instead.
    pub fn scroll_to(&mut self, ix: usize, cx: &mut Context<Self>) {
        if ix >= self.len() {
            self.scroll_to_end(cx);
            return;
        }
        self.glide = None;
        self.list.scroll_to(ListOffset {
            item_ix: ix,
            offset_in_item: px(0.),
        });
        cx.notify();
    }

    /// Whether it keeps the newest message in view as the conversation grows.
    pub fn is_following(&self) -> bool {
        self.list.is_following_tail()
    }

    /// How many messages came while the view was away from the end; none
    /// once it is back.
    pub fn unseen(&self) -> usize {
        self.unseen
    }

    /// `count` keys no message has had.
    fn new_keys(&mut self, count: usize) -> Range<u64> {
        let start = self.next_key;
        self.next_key += count as u64;
        start..self.next_key
    }

    /// Back at the end: nothing it shows is unseen any more.
    fn came_back(&mut self) {
        self.away = false;
        self.unseen = 0;
    }

    /// After a scroll by the person: a jump under way stops where it is,
    /// and the list looks again at where it stands.
    fn scrolled(this: &WeakEntity<Self>, cx: &mut App) {
        let Some(this) = this.upgrade() else {
            return;
        };
        this.update(cx, |this, cx| {
            this.glide = None;
            this.look(cx);
        });
    }

    /// Looks at where the list stands after a frame, or a scroll: whether it is
    /// away from the end, whether the top is near. Tells the view only when
    /// one of them changed, as every scroll would otherwise draw every message
    /// again.
    pub(super) fn look(&mut self, cx: &mut Context<Self>) {
        // Everything drawn so far has been seen once.
        self.news_from = self.len();
        let view = self.list.viewport_bounds().size.height;
        if view <= px(0.) {
            return;
        }
        let max = self.list.max_offset_for_scrollbar().y;
        let scrollable = max > px(0.);
        let at_end = self.list.is_scrolled_to_end().unwrap_or(!scrollable);
        let away = self.glide.is_none() && scrollable && !self.is_following() && !at_end;
        let top = -self.list.scroll_px_offset_for_scrollbar().y;
        let near_top = !self.is_empty() && top <= view;
        if top > view * 2. {
            self.top_armed = true;
        }
        if !away {
            self.unseen = 0;
        }
        if (away, near_top) != (self.away, self.near_top) {
            self.away = away;
            self.near_top = near_top;
            cx.notify();
        }
    }

    /// Whether the view is away from the end, so that the jump button shows.
    pub(super) fn is_away(&self) -> bool {
        self.away
    }

    /// Whether reaching the top is to be told now; told, it is not again
    /// until the view has gone away from the top or older messages came.
    pub(super) fn take_reached_top(&mut self) -> bool {
        let reached = self.near_top && self.top_armed && !self.is_empty();
        if reached {
            self.top_armed = false;
        }
        reached
    }

    /// The list GPUI lays out.
    pub(super) fn list(&self) -> &ListState {
        &self.list
    }

    /// The element id of message `ix`'s row, the same wherever it moves.
    pub(super) fn row_id(&self, ix: usize) -> ElementId {
        let key = self.keys.get(ix).copied().unwrap_or(u64::MAX - ix as u64);
        ElementId::from(("neo-chat-row", key))
    }

    /// Whether message `ix` is drawn for the first time as news, and may tell
    /// a screen reader of itself: it came at the end since the list was last
    /// drawn.
    pub(super) fn is_news(&self, ix: usize) -> bool {
        ix >= self.news_from
    }

    /// Gives the list the height a message is taken to be until it is drawn,
    /// once, now that a frame knows how big a rem is.
    pub(super) fn guess(&mut self, rem: Pixels) {
        if !self.guessed {
            self.guessed = true;
            let _ = self.list.clone().with_uniform_item_height(rem * GUESS);
        }
    }

    /// Moves the view as a key asks. Up stops following the conversation;
    /// down to the end, or End, follows it again.
    pub(super) fn step(&mut self, step: Step, cx: &mut Context<Self>) {
        self.glide = None;
        let view = self.list.viewport_bounds().size.height;
        match step {
            Step::By(by) => self.list.scroll_by(by),
            Step::Page { down, overlap } => {
                let by = (view - overlap).max(overlap);
                self.list.scroll_by(if down { by } else { -by });
            }
            Step::Top => self.list.scroll_to(ListOffset {
                item_ix: 0,
                offset_in_item: px(0.),
            }),
            Step::End => {
                self.list.set_follow_mode(FollowMode::Tail);
                self.came_back();
            }
        }
        cx.notify();
    }

    /// What the jump button does: to the newest message, gliding there when
    /// the look lets things move, and following the conversation again.
    pub(super) fn jump_to_latest(&mut self, now: Instant, cx: &mut Context<Self>) {
        if neo_look::motion(cx) != Motion::Full {
            self.scroll_to_end(cx);
            return;
        }
        let view = self.list.viewport_bounds().size.height;
        let max = self.list.max_offset_for_scrollbar().y;
        let mut from = -self.list.scroll_px_offset_for_scrollbar().y;
        // From far up, leap to a little above the end first: gliding over the
        // whole conversation would be a blur.
        let nearest = max - view * GLIDE_VIEWS;
        if from < nearest {
            from = nearest;
            self.list.set_offset_from_scrollbar(point(px(0.), -from));
        }
        self.glide = Some(Glide { from, started: now });
        self.came_back();
        cx.notify();
    }

    /// Moves a jump under way on to where it is at `now`, before the list is
    /// laid out. Says whether it goes on, for another frame.
    pub(super) fn glide(&mut self, now: Instant) -> bool {
        let Some(glide) = self.glide else {
            return false;
        };
        if self.list.is_scrollbar_dragging() {
            // The person took the scrollbar: theirs, not the jump's.
            self.glide = None;
            return false;
        }
        let along = now.saturating_duration_since(glide.started).as_secs_f32()
            / GLIDE.as_secs_f32().max(f32::EPSILON);
        // Where the end is now: messages coming into view as it glides are
        // measured, and move it.
        let end = self.list.max_offset_for_scrollbar().y;
        if along >= 1. || end <= glide.from {
            self.glide = None;
            self.list.set_follow_mode(FollowMode::Tail);
            return false;
        }
        let to = glide.from + (end - glide.from) * ease_out_quint(along);
        self.list.set_offset_from_scrollbar(point(px(0.), -to));
        true
    }

    /// Whether a jump is under way.
    #[cfg(test)]
    pub(super) fn is_gliding(&self) -> bool {
        self.glide.is_some()
    }
}
