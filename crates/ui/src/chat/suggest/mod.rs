// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The list a prompt box opens as the person types a trigger: `/` for the
//! app's commands, `@` for people and files to mention, or a character of
//! the app's own ([`PromptTrigger`]).
//!
//! What follows the trigger up to the caret is the query. The list shows
//! the app's [`PromptSuggestion`]s for it: those of a list it gave, that
//! hold the query in their label or a search alias, or those it answers
//! with when asked ([`PromptInputEvent::Suggest`],
//! [`PromptInputState::set_suggestions`]). It opens under the trigger, or
//! over the box when there is no room below, and the words keep the focus:
//! Up and Down move along it (and go round), Page Up and Page Down by a
//! list's height, Enter and Tab take the one the keys are on, Escape closes
//! it. A space, the caret leaving the word or the trigger deleted close it
//! too.
//!
//! A command taken writes its text in place of what was typed (`/summarise
//! `), or clears it and is [`PromptInputEvent::Command`] for the app to run.
//! A mention taken becomes a chip in the words, which the caret passes and
//! Backspace takes away whole, and goes with the prompt as a
//! [`PromptMention`].

use std::fmt;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::SharedString;
use gpui_kit::component::Icon;
use neo_look::PROMPT_SUGGESTIONS;

use crate::ui_text;

mod list;
mod state;

pub(super) use list::{mention_chip, popup};
pub(super) use state::{ListKey, Suggestions};

/// What a trigger's suggestions are, and so what one taken does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The app's commands: one taken writes its text, or runs.
    Commands,
    /// What can be mentioned: one taken becomes a chip.
    Mentions,
}

/// A character that opens a list of suggestions as it is typed in a prompt
/// box, given to the box with [`PromptInputState::trigger`].
///
/// ```ignore
/// PromptInputState::new(window, cx)
///     .trigger(PromptTrigger::commands('/').suggestions(commands))
///     .trigger(PromptTrigger::mentions('@').asynchronous(true))
/// ```
#[derive(Clone)]
pub struct PromptTrigger {
    character: char,
    /// Other characters typed for it, such as an input method's.
    also: Vec<char>,
    kind: Kind,
    at_start: bool,
    items: Rc<[PromptSuggestion]>,
    asynchronous: bool,
    label: Option<SharedString>,
    rows: usize,
}

impl PromptTrigger {
    /// The app's commands under `character`, such as `/`. The list opens
    /// only when it is typed at the very start of the box, as most chat apps
    /// do; a command taken writes its text in place of what was typed, or,
    /// if it [runs](PromptSuggestion::runs), clears it and is
    /// [`PromptInputEvent::Command`].
    ///
    /// `/` opens it as typed by a Chinese input method too, which writes the
    /// full-width `／` or, for the same key, `、`: no Chinese message starts
    /// with either. [`Self::alternatives`] changes them.
    pub fn commands(character: char) -> Self {
        let also = if character == '/' {
            vec!['／', '、']
        } else {
            Vec::new()
        };
        Self::of(character, also, Kind::Commands, true)
    }

    /// What can be mentioned under `character`, such as `@` for people and
    /// files, or `#` for channels. The list opens when it is typed at the
    /// start of the box, after a space or a line's start, or after Chinese,
    /// Japanese or Korean text or an opening bracket, but not after a letter
    /// or a digit, as in an e-mail address. One taken becomes a chip in the
    /// words, which goes with the prompt as a [`PromptMention`].
    ///
    /// `@` opens it as the full-width `＠` too.
    pub fn mentions(character: char) -> Self {
        let also = if character == '@' {
            vec!['＠']
        } else {
            Vec::new()
        };
        Self::of(character, also, Kind::Mentions, false)
    }

    fn of(character: char, also: Vec<char>, kind: Kind, at_start: bool) -> Self {
        Self {
            character,
            also,
            kind,
            at_start,
            items: Rc::from(Vec::new()),
            asynchronous: false,
            label: None,
            rows: PROMPT_SUGGESTIONS,
        }
    }

    /// The other characters that open the list as its own does, in place of
    /// those it comes with: none, to open it on its own character alone.
    pub fn alternatives(mut self, characters: impl IntoIterator<Item = char>) -> Self {
        self.also = characters.into_iter().collect();
        self
    }

    /// Whether the list opens only when the character is typed at the very
    /// start of the box: commands' do, mentions' do not.
    pub fn at_start_only(mut self, at_start: bool) -> Self {
        self.at_start = at_start;
        self
    }

    /// What the list offers: those that hold what is typed after the
    /// character in their label or one of their search aliases, case aside,
    /// those that start with it first.
    pub fn suggestions(mut self, suggestions: impl IntoIterator<Item = PromptSuggestion>) -> Self {
        self.items = suggestions.into_iter().collect();
        self
    }

    /// Whether the app answers what the list shows, each time what is typed
    /// changes: the box asks with [`PromptInputEvent::Suggest`], shows a row
    /// that says it is loading until
    /// [`PromptInputState::set_suggestions`] answers, and shows the answer
    /// as it is given. An answer for a query no longer typed is not shown.
    pub fn asynchronous(mut self, asynchronous: bool) -> Self {
        self.asynchronous = asynchronous;
        self
    }

    /// What a screen reader calls the list, such as "People": "Commands" or
    /// "Mentions" without it.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.label = Some(said.into());
        self
    }

    /// How many rows the list shows before it scrolls:
    /// [`PROMPT_SUGGESTIONS`] without this, and never fewer than one.
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// The character the list opens on, as the app gave it.
    pub fn character(&self) -> char {
        self.character
    }

    fn opens_on(&self, character: char) -> bool {
        character == self.character || self.also.contains(&character)
    }

    fn list_label(&self) -> SharedString {
        self.label.clone().unwrap_or_else(|| match self.kind {
            Kind::Commands => ui_text!("prompt.commands"),
            Kind::Mentions => ui_text!("prompt.mentions"),
        })
    }
}

/// One thing a list of suggestions offers: a command, a person or a file.
#[derive(Clone)]
pub struct PromptSuggestion {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    icon: Option<Icon>,
    aliases: Rc<[SharedString]>,
    insert: Option<SharedString>,
    runs: bool,
}

impl PromptSuggestion {
    /// A suggestion shown as `label`, which gives the app back `value`
    /// when it is taken: a command's name, a person's id, a file's path.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            aliases: Rc::from(Vec::new()),
            insert: None,
            runs: false,
        }
    }

    /// A few words after the label, quieter: what a command does, a
    /// person's role, a file's folder.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Other names it is found by, which are not shown: a Chinese name's
    /// pinyin and its initials (`"zhangwei"`, `"zw"`), a command's English
    /// name.
    pub fn search_aliases(
        mut self,
        aliases: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.aliases = aliases.into_iter().map(Into::into).collect();
        self
    }

    /// For a command: what it writes in place of what was typed, such as
    /// `"/summarise "`. Without it, the trigger, the label and a space.
    pub fn insert_text(mut self, text: impl Into<SharedString>) -> Self {
        self.insert = Some(text.into());
        self
    }

    /// For a command: whether it runs when taken, as `/clear` does, rather
    /// than writing anything. What was typed is cleared, and the app hears
    /// [`PromptInputEvent::Command`].
    pub fn runs(mut self, runs: bool) -> Self {
        self.runs = runs;
        self
    }

    /// What the app gets back when it is taken.
    pub fn value(&self) -> &SharedString {
        &self.value
    }

    /// What it is shown as.
    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Whether `query` finds it, as the box filters a list it was given:
    /// its label or one of its search aliases holds `query`, case aside.
    /// For an app that answers [asynchronously](PromptTrigger::asynchronous)
    /// from a list of its own.
    pub fn matches(&self, query: &str) -> bool {
        crate::select::found(&self.label, &self.aliases, query)
    }

    /// How well `query` finds it, lower first: its label or an alias starts
    /// with it, a word of its label does, or it is only held somewhere.
    fn rank(&self, query: &str) -> Option<u8> {
        if query.is_empty() {
            return Some(0);
        }
        if !self.matches(query) {
            return None;
        }
        let query = query.to_lowercase();
        let label = self.label.to_lowercase();
        let starts = std::iter::once(label.clone())
            .chain(self.aliases.iter().map(|alias| alias.to_lowercase()))
            .any(|name| name.starts_with(&query));
        Some(if starts {
            0
        } else if label
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| word.starts_with(&query))
        {
            1
        } else {
            2
        })
    }

    /// What a screen reader calls its row: its label, and what it is.
    fn said(&self) -> SharedString {
        match &self.description {
            Some(description) => format!(
                "{}{}{description}",
                self.label,
                ui_text!("prompt.separator")
            )
            .into(),
            None => self.label.clone(),
        }
    }
}

impl fmt::Debug for PromptSuggestion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PromptSuggestion")
            .field("value", &self.value)
            .field("label", &self.label)
            .field("description", &self.description)
            .field("aliases", &self.aliases)
            .field("insert", &self.insert)
            .field("runs", &self.runs)
            .finish_non_exhaustive()
    }
}

/// What a list of suggestions asks the app to show, for a trigger that is
/// [asynchronous](PromptTrigger::asynchronous): the app answers with
/// [`PromptInputState::set_suggestions`], giving back the same two.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SuggestionQuery {
    /// The trigger's character, as the app gave it (`@`, even when `＠` was
    /// typed).
    pub trigger: char,
    /// What is typed after it, up to the caret: empty as the list opens.
    pub query: SharedString,
}

/// A command the person took that [runs](PromptSuggestion::runs).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PromptCommand {
    /// The trigger's character, as the app gave it.
    pub trigger: char,
    /// The suggestion's value.
    pub value: SharedString,
    /// The suggestion's label.
    pub label: SharedString,
}

/// A mention in the words: who or what, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PromptMention {
    /// The trigger's character, as the app gave it.
    pub trigger: char,
    /// The suggestion's value (its label, if it had none).
    pub value: SharedString,
    /// The suggestion's label, which the chip shows after the trigger.
    pub label: SharedString,
    /// Where the chip's text (`@Ada Lovelace`) is in the words, in bytes:
    /// in [`PromptSubmission::text`](super::PromptSubmission::text), for a
    /// mention sent.
    pub range: Range<usize>,
}

/// What is being typed after a trigger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Typed {
    /// Which trigger, by its place among the box's.
    pub trigger: usize,
    /// Where its character is, in bytes.
    pub start: usize,
    /// What is typed after it, up to the caret.
    pub query: Range<usize>,
    /// Where the word it starts ends: a suggestion taken writes over
    /// `start..end`.
    pub end: usize,
}

/// Whether a mention's trigger opens its list after `before`: a space, an
/// opening bracket or quote, or Chinese, Japanese or Korean text, where
/// words are not spaced; not a letter or a digit, as in `ada@example.com`.
fn opens_after(before: char) -> bool {
    before.is_whitespace() || is_cjk(before) || "([{\"'“‘«（【「『《〈".contains(before)
}

/// Whether `c` is Chinese, Japanese or Korean, their punctuation or a
/// full-width form.
fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{2E80}'..='\u{9FFF}'
        | '\u{AC00}'..='\u{D7AF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FE30}'..='\u{FE4F}'
        | '\u{FF00}'..='\u{FFEF}'
        | '\u{20000}'..='\u{3FFFF}')
}

/// What is being typed after one of `triggers` in `text`, with the caret
/// at `caret` and chips at `chips`: the last trigger character in the word
/// up to the caret, if it opens its list where it stands.
pub(super) fn typed(
    text: &str,
    caret: usize,
    chips: &[Range<usize>],
    triggers: &[PromptTrigger],
) -> Option<Typed> {
    if caret > text.len() || !text.is_char_boundary(caret) {
        return None;
    }
    if chips
        .iter()
        .any(|chip| chip.start < caret && caret < chip.end)
    {
        return None;
    }
    // The word up to the caret: back to a space, a line's start or a chip.
    let before = &text[..caret];
    let mut from = before
        .char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map_or(0, |(at, c)| at + c.len_utf8());
    if let Some(chip) = chips
        .iter()
        .map(|chip| chip.end)
        .filter(|&end| end <= caret)
        .max()
    {
        from = from.max(chip);
    }
    let (at, character) = text[from..caret]
        .char_indices()
        .rev()
        .find(|(_, c)| triggers.iter().any(|trigger| trigger.opens_on(*c)))?;
    let start = from + at;
    let index = triggers
        .iter()
        .position(|trigger| trigger.opens_on(character))?;
    let opens = if triggers[index].at_start {
        start == 0
    } else {
        text[..start].chars().next_back().is_none_or(opens_after)
    };
    if !opens {
        return None;
    }
    // The word goes on past the caret, to a space or a chip.
    let next_chip = chips
        .iter()
        .map(|chip| chip.start)
        .filter(|&chip| chip >= caret)
        .min()
        .unwrap_or(text.len());
    let end = text[caret..]
        .find(char::is_whitespace)
        .map_or(text.len(), |at| caret + at)
        .min(next_chip);
    Some(Typed {
        trigger: index,
        start,
        query: start + character.len_utf8()..caret,
        end,
    })
}

/// Where `query` is in `label`, case aside, in bytes of `label`: the part
/// its row shows heavier, in the accent's ink.
fn matched(label: &str, query: &str) -> Option<Range<usize>> {
    let query: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if query.is_empty() {
        return None;
    }
    let chars: Vec<(char, usize, usize)> = label
        .char_indices()
        .flat_map(|(at, c)| {
            c.to_lowercase()
                .map(move |lower| (lower, at, at + c.len_utf8()))
        })
        .collect();
    let found = chars
        .windows(query.len())
        .position(|window| window.iter().map(|(c, _, _)| c).eq(query.iter()))?;
    Some(chars[found].1..chars[found + query.len() - 1].2)
}

/// The suggestions of `items` that `query` finds, best first.
fn ranked(items: &[PromptSuggestion], query: &str) -> Rc<[PromptSuggestion]> {
    let mut found: Vec<(u8, &PromptSuggestion)> = items
        .iter()
        .filter_map(|item| Some((item.rank(query)?, item)))
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, item)| item.clone()).collect()
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::{PromptSuggestion, PromptTrigger, matched, ranked, typed};

    fn triggers() -> Vec<PromptTrigger> {
        vec![PromptTrigger::commands('/'), PromptTrigger::mentions('@')]
    }

    fn query(text: &str, caret: usize) -> Option<(usize, String, usize)> {
        let found = typed(text, caret, &[], &triggers())?;
        Some((found.trigger, text[found.query].to_owned(), found.end))
    }

    #[::core::prelude::v1::test]
    fn a_command_opens_only_at_the_very_start() {
        assert_eq!(query("/", 1), Some((0, String::new(), 1)));
        assert_eq!(query("/sum", 4), Some((0, "sum".into(), 4)));
        assert_eq!(query("see /sum", 8), None, "not after words");
        assert_eq!(query(" /sum", 5), None, "not after a space either");
        assert_eq!(query("/sum it", 7), None, "a space ends it");
        assert_eq!(query("/usr/bin", 8), None, "a path is no command");
        // Typed through a Chinese input method.
        assert_eq!(query("、zj", "、zj".len()), Some((0, "zj".into(), 5)));
        assert_eq!(query("／zj", "／zj".len()), Some((0, "zj".into(), 5)));
    }

    #[::core::prelude::v1::test]
    fn a_mention_opens_after_a_space_or_chinese_but_not_a_letter() {
        assert_eq!(query("@", 1), Some((1, String::new(), 1)));
        assert_eq!(query("ask @ad", 7), Some((1, "ad".into(), 7)));
        assert_eq!(query("ask\n@ad", 7), Some((1, "ad".into(), 7)));
        assert_eq!(query("ada@example", 11), None);
        assert_eq!(
            query("问一下@张", "问一下@张".len()),
            Some((1, "张".into(), 13))
        );
        assert_eq!(query("(@ad", 4), Some((1, "ad".into(), 4)));
        assert_eq!(query("hi ＠ad", "hi ＠ad".len()), Some((1, "ad".into(), 8)));
        // The caret in the word: the query is up to it, the word goes on.
        assert_eq!(query("ask @adams now", 7), Some((1, "ad".into(), 10)));
        // Moved out of it.
        assert_eq!(query("ask @ad now", 11), None);
        assert_eq!(query("ask @ad now", 3), None);
    }

    #[::core::prelude::v1::test]
    fn a_chip_is_not_typed_again() {
        let triggers = triggers();
        // "@Ada" is a chip; the caret just after it.
        let chip = [Range { start: 0, end: 4 }];
        assert_eq!(typed("@Ada", 4, &chip, &triggers), None);
        assert_eq!(typed("@Ada x", 6, &chip, &triggers), None);
        let after = typed("@Ada @b", 7, &chip, &triggers).expect("a new one");
        assert_eq!(after.query, 6..7);
    }

    #[::core::prelude::v1::test]
    fn a_list_is_filtered_by_labels_and_aliases_and_ranked() {
        let items = vec![
            PromptSuggestion::new("lina", "李娜").search_aliases(["lina", "ln"]),
            PromptSuggestion::new("ada", "Ada Lovelace"),
            PromptSuggestion::new("zw", "张伟").search_aliases(["zhangwei", "zw"]),
            PromptSuggestion::new("bel", "Isabel Love"),
        ];
        let labels = |query: &str| -> Vec<String> {
            ranked(&items, query)
                .iter()
                .map(|item| item.label().to_string())
                .collect()
        };
        assert_eq!(labels("").len(), 4, "all of them before anything is typed");
        assert_eq!(labels("zw"), ["张伟"]);
        assert_eq!(labels("ZHANG"), ["张伟"]);
        assert_eq!(labels("love"), ["Ada Lovelace", "Isabel Love"]);
        assert_eq!(labels("l"), ["李娜", "Ada Lovelace", "Isabel Love"]);
        assert!(labels("x").is_empty());
        assert!(items[0].matches("LN"));
    }

    #[::core::prelude::v1::test]
    fn the_part_typed_is_found_in_the_label_case_aside() {
        assert_eq!(matched("Ada Lovelace", "love"), Some(4..8));
        assert_eq!(matched("张伟", "伟"), Some(3..6));
        assert_eq!(matched("Straße", "SS"), None);
        assert_eq!(matched("Ada", ""), None);
        assert_eq!(matched("Ada", "x"), None);
    }
}
