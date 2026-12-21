// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Typing a choice's name to go to it, in a select that is not searched, as
//! a native select and the web's select-only combo box do: the first letters
//! of a name go to the first choice whose name starts with them; the same
//! letter again goes on to the next such choice; a pause of
//! [`TYPEAHEAD_RESET`] starts afresh.

use std::time::{Duration, Instant};

use neo_look::TYPEAHEAD_RESET;

/// What has been typed so far, and when the last key came.
#[derive(Debug, Default)]
pub(crate) struct Typeahead {
    typed: String,
    last: Option<Instant>,
}

impl Typeahead {
    /// Adds `text`, typed at `now`, and gives what to look for. A pause of
    /// [`TYPEAHEAD_RESET`] or more since the last key starts afresh.
    pub(crate) fn push(&mut self, text: &str, now: Instant) -> &str {
        self.push_after(text, now, TYPEAHEAD_RESET)
    }

    fn push_after(&mut self, text: &str, now: Instant, reset: Duration) -> &str {
        let paused = self
            .last
            .is_none_or(|last| now.saturating_duration_since(last) >= reset);
        if paused {
            self.typed.clear();
        }
        self.typed.push_str(text);
        self.last = Some(now);
        &self.typed
    }

    /// Forgets what was typed: the list closed, or the choice was made.
    pub(crate) fn reset(&mut self) {
        self.typed.clear();
        self.last = None;
    }
}

/// The choice `typed` goes to, out of `names` (each with whether it can be
/// chosen), from the one at `current`.
///
/// One letter, or the same letter again and again, goes to the next choice
/// after `current` whose name starts with it, round from the end. Several
/// letters go to the first choice from `current` on whose name starts with
/// them all, so that typing on keeps the choice that still fits. Case is
/// not minded; choices that cannot be chosen are passed over.
pub(crate) fn find<'a>(
    names: impl IntoIterator<Item = (&'a str, bool)>,
    current: Option<usize>,
    typed: &str,
) -> Option<usize> {
    let names: Vec<(String, bool)> = names
        .into_iter()
        .map(|(name, enabled)| (name.to_lowercase(), enabled))
        .collect();
    let typed = typed.to_lowercase();
    let first = typed.chars().next()?;
    let len = names.len();
    if len == 0 {
        return None;
    }
    let one_letter = typed.chars().all(|letter| letter == first);
    let (wanted, start) = if one_letter {
        (first.to_string(), current.map_or(0, |at| at + 1))
    } else {
        (typed, current.unwrap_or(0))
    };
    (0..len)
        .map(|step| (start + step) % len)
        .find(|&at| names[at].1 && names[at].0.starts_with(&wanted))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::{Typeahead, find};

    const FRUIT: [(&str, bool); 6] = [
        ("Apple", true),
        ("Apricot", true),
        ("Banana", true),
        ("Blueberry", false),
        ("Cherry", true),
        ("banana split", true),
    ];

    #[::core::prelude::v1::test]
    fn a_letter_goes_to_the_next_name_it_starts_and_round_again() {
        assert_eq!(find(FRUIT, None, "a"), Some(0));
        assert_eq!(find(FRUIT, Some(0), "a"), Some(1));
        assert_eq!(find(FRUIT, Some(1), "a"), Some(0), "round from the end");
        assert_eq!(find(FRUIT, Some(4), "C"), Some(4), "the only one stays");
        // The same letter again cycles too.
        assert_eq!(find(FRUIT, Some(0), "aa"), Some(1));
        assert_eq!(find(FRUIT, Some(1), "aaa"), Some(0));
    }

    #[::core::prelude::v1::test]
    fn letters_that_go_on_keep_the_choice_that_still_fits() {
        assert_eq!(find(FRUIT, Some(0), "ap"), Some(0));
        assert_eq!(find(FRUIT, Some(0), "apr"), Some(1));
        assert_eq!(find(FRUIT, Some(2), "banana s"), Some(5));
        assert_eq!(find(FRUIT, Some(0), "kiwi"), None);
        assert_eq!(find(FRUIT, Some(0), ""), None);
        assert_eq!(find([], None, "a"), None);
    }

    #[::core::prelude::v1::test]
    fn a_choice_that_cannot_be_chosen_is_passed_over() {
        // Blueberry cannot be chosen: from Banana, "b" goes on to the split.
        assert_eq!(find(FRUIT, Some(2), "b"), Some(5));
        assert_eq!(find(FRUIT, Some(2), "bl"), None);
    }

    #[::core::prelude::v1::test]
    fn names_in_other_scripts_are_found_too() {
        let fonts = [
            ("宋体", true),
            ("黑体", true),
            ("楷体", true),
            ("Ärger", true),
        ];
        assert_eq!(find(fonts, Some(0), "黑"), Some(1));
        assert_eq!(find(fonts, None, "ä"), Some(3));
    }

    #[::core::prelude::v1::test]
    fn a_pause_starts_afresh() {
        let start = Instant::now();
        let mut typed = Typeahead::default();
        assert_eq!(typed.push("b", start), "b");
        assert_eq!(typed.push("a", start + Duration::from_millis(400)), "ba");
        // A second since the last key: afresh.
        assert_eq!(typed.push("c", start + Duration::from_millis(1400)), "c");
        assert_eq!(typed.push("h", start + Duration::from_millis(2300)), "ch");
        typed.reset();
        assert_eq!(typed.push("x", start + Duration::from_millis(2400)), "x");
    }
}
