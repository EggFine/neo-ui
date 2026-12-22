// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a message tells a screen reader of itself, and when: a reply once,
//! as it finishes; an error once, as it comes. Never a piece of a reply as
//! it streams in.

use std::cell::Cell;

use gpui_kit::SharedString;

use super::ChatRole;

thread_local! {
    /// Whether the messages being drawn are history: in a list, messages
    /// that were there before it was first drawn, or came in above, or have
    /// been drawn before and scroll into view again. See [`as_history`].
    static HISTORY: Cell<bool> = const { Cell::new(false) };
}

/// Draws (lays out) what `draw` draws with its messages taken as history, or
/// as news. A message met for the first time as history tells a screen reader
/// nothing of itself: an error the conversation had for a while is not said
/// again each time it scrolls into view. It is still heard when it changes,
/// such as a reply that finishes.
pub(super) fn as_history<R>(history: bool, draw: impl FnOnce() -> R) -> R {
    let was = HISTORY.replace(history);
    let drawn = draw();
    HISTORY.set(was);
    drawn
}

/// Whether the message being drawn is history ([`as_history`]).
pub(super) fn is_history() -> bool {
    HISTORY.get()
}

/// How a screen reader is told something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Urgency {
    /// After what it is saying already.
    Polite,
    /// At once, over what it is saying.
    Assertive,
}

/// Something a message is telling a screen reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Said {
    pub(super) text: SharedString,
    pub(super) urgency: Urgency,
}

/// What a message has been, frame to frame, and what it is saying now.
#[derive(Debug, Default)]
pub(super) struct Heard {
    /// The role and the streaming flag it was last drawn with: none before
    /// its first frame.
    last: Option<(ChatRole, bool)>,
    said: Option<Said>,
    /// Which announcement is the newest, so that the end of an older one's
    /// time leaves a newer one alone.
    generation: u64,
}

impl Heard {
    /// Takes in how the message is drawn now. Gives back the generation of
    /// an announcement that starts with this frame, whose time is to be
    /// ended later ([`Self::end`]); none when nothing new is said.
    ///
    /// `finished` and `failed` say the words, and are asked only when they
    /// are said.
    pub(super) fn see(
        &mut self,
        role: ChatRole,
        streaming: bool,
        finished: impl FnOnce() -> SharedString,
        failed: impl FnOnce() -> SharedString,
    ) -> Option<u64> {
        let last = self.last.replace((role, streaming));
        let said = match (role, last) {
            // An error is said as it comes, and when a message turns into one.
            (ChatRole::Error, None) => Some((failed(), Urgency::Assertive)),
            (ChatRole::Error, Some((was, _))) if was != ChatRole::Error => {
                Some((failed(), Urgency::Assertive))
            }
            // A reply is said once, when it stops streaming.
            (ChatRole::Assistant, Some((ChatRole::Assistant, true))) if !streaming => {
                Some((finished(), Urgency::Polite))
            }
            _ => None,
        };
        match said {
            Some((text, urgency)) => {
                self.generation = self.generation.wrapping_add(1);
                self.said = Some(Said { text, urgency });
                Some(self.generation)
            }
            None => {
                if streaming {
                    // Written again: its next end is news again.
                    self.said = None;
                }
                None
            }
        }
    }

    /// Takes in how a message met for the first time as history is drawn,
    /// so that what it is says nothing; only a change from it is news.
    pub(super) fn known(&mut self, role: ChatRole, streaming: bool) {
        if self.last.is_none() {
            self.last = Some((role, streaming));
        }
    }

    /// What it is saying now, if anything.
    pub(super) fn said(&self) -> Option<&Said> {
        self.said.as_ref()
    }

    /// Ends the announcement of `generation`, if it is still the newest.
    /// Says whether there was one to end.
    pub(super) fn end(&mut self, generation: u64) -> bool {
        if self.generation != generation || self.said.is_none() {
            return false;
        }
        self.said = None;
        true
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::SharedString;

    use super::{ChatRole, Heard, Urgency};

    fn see(heard: &mut Heard, role: ChatRole, streaming: bool) -> Option<u64> {
        heard.see(
            role,
            streaming,
            || SharedString::from("done"),
            || SharedString::from("failed"),
        )
    }

    #[::core::prelude::v1::test]
    fn a_reply_is_said_once_when_it_stops_streaming() {
        let mut heard = Heard::default();
        assert_eq!(see(&mut heard, ChatRole::Assistant, true), None);
        for _ in 0..20 {
            assert_eq!(see(&mut heard, ChatRole::Assistant, true), None);
            assert!(heard.said().is_none(), "no piece of it is said");
        }
        let started = see(&mut heard, ChatRole::Assistant, false).expect("said at the end");
        let said = heard.said().expect("saying it");
        assert_eq!(said.text.as_ref(), "done");
        assert_eq!(said.urgency, Urgency::Polite);
        // Drawn again, it says nothing new.
        for _ in 0..5 {
            assert_eq!(see(&mut heard, ChatRole::Assistant, false), None);
        }
        assert!(heard.end(started));
        assert!(heard.said().is_none());
        assert!(!heard.end(started), "ended once");
    }

    #[::core::prelude::v1::test]
    fn a_reply_drawn_finished_says_nothing() {
        let mut heard = Heard::default();
        for _ in 0..3 {
            assert_eq!(see(&mut heard, ChatRole::Assistant, false), None);
        }
        assert!(heard.said().is_none());
    }

    #[::core::prelude::v1::test]
    fn a_reply_written_again_is_said_again_when_it_ends() {
        let mut heard = Heard::default();
        see(&mut heard, ChatRole::Assistant, true);
        let first = see(&mut heard, ChatRole::Assistant, false).expect("first end");
        see(&mut heard, ChatRole::Assistant, true);
        assert!(
            heard.said().is_none(),
            "the old news goes as it is written again"
        );
        let second = see(&mut heard, ChatRole::Assistant, false).expect("second end");
        assert_ne!(first, second);
        // The first one's time running out leaves the second alone.
        assert!(!heard.end(first));
        assert!(heard.said().is_some());
        assert!(heard.end(second));
    }

    #[::core::prelude::v1::test]
    fn an_error_is_said_at_once_and_only_once() {
        let mut heard = Heard::default();
        let started = see(&mut heard, ChatRole::Error, false).expect("said as it comes");
        let said = heard.said().expect("saying it");
        assert_eq!(said.text.as_ref(), "failed");
        assert_eq!(said.urgency, Urgency::Assertive);
        for _ in 0..5 {
            assert_eq!(see(&mut heard, ChatRole::Error, false), None);
        }
        assert!(heard.end(started));
        assert_eq!(see(&mut heard, ChatRole::Error, false), None);
        assert!(heard.said().is_none());
    }

    #[::core::prelude::v1::test]
    fn a_reply_that_fails_is_said_as_an_error_not_as_finished() {
        let mut heard = Heard::default();
        see(&mut heard, ChatRole::Assistant, true);
        see(&mut heard, ChatRole::Error, false).expect("the error is said");
        assert_eq!(
            heard.said().map(|said| said.urgency),
            Some(Urgency::Assertive)
        );
    }

    #[::core::prelude::v1::test]
    fn history_says_nothing_of_itself_but_a_change_is_news() {
        let mut heard = Heard::default();
        heard.known(ChatRole::Error, false);
        assert_eq!(see(&mut heard, ChatRole::Error, false), None);
        assert!(heard.said().is_none(), "an old error is not said again");

        let mut heard = Heard::default();
        heard.known(ChatRole::Assistant, true);
        assert_eq!(see(&mut heard, ChatRole::Assistant, true), None);
        see(&mut heard, ChatRole::Assistant, false).expect("its end is news");

        // Known only the first time: a message already met is not reset.
        let mut heard = Heard::default();
        see(&mut heard, ChatRole::Assistant, true);
        heard.known(ChatRole::Assistant, false);
        see(&mut heard, ChatRole::Assistant, false).expect("still news");
    }

    #[::core::prelude::v1::test]
    fn users_and_notes_say_nothing_by_themselves() {
        for role in [ChatRole::User, ChatRole::System] {
            let mut heard = Heard::default();
            for streaming in [true, true, false, false] {
                assert_eq!(see(&mut heard, role, streaming), None, "{role:?}");
            }
        }
    }
}
