// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a prompt box keeps of its triggers and the list one of them opened,
//! and how the list follows the typing, the keys and the pointer.

use std::ops::Range;
use std::rc::Rc;

use gpui_kit::base::input::{InlineToken, InputContent};
use gpui_kit::*;

use super::super::prompt::{PromptInputEvent, PromptInputState};
use super::{
    Kind, PromptCommand, PromptMention, PromptSuggestion, PromptTrigger, SuggestionQuery, ranked,
    typed,
};
use crate::select::Dropped;
use crate::{SmoothUniformScroll, ui_text};

/// The list as it is open.
pub(super) struct Shown {
    pub(super) trigger: usize,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) query: SharedString,
    pub(super) rows: Rc<[PromptSuggestion]>,
    pub(super) highlighted: Option<usize>,
    /// Asked the app, and not answered yet.
    pub(super) waiting: bool,
    /// How many rows a screen reader was last told of.
    pub(super) told: Option<usize>,
}

/// A prompt box's triggers and the list one of them opened.
pub(in crate::chat) struct Suggestions {
    pub(super) triggers: Vec<PromptTrigger>,
    pub(super) shown: Option<Shown>,
    /// The trigger the person closed the list of, by where it is: it stays
    /// closed while that word is typed.
    pub(super) dismissed: Option<usize>,
    /// The caret, the length of the words and the changes the last look
    /// was taken at: the field tells of every blink of its caret too.
    pub(super) looked: Option<(usize, usize, u64, bool)>,
    /// How many times the words changed.
    pub(super) changes: u64,
    pub(super) scroll: SmoothUniformScroll,
    pub(super) dropped: Dropped,
}

impl Default for Suggestions {
    fn default() -> Self {
        Self {
            triggers: Vec::new(),
            shown: None,
            dismissed: None,
            looked: None,
            changes: 0,
            scroll: SmoothUniformScroll::new(),
            dropped: Dropped::default(),
        }
    }
}

impl Suggestions {
    /// Counts a change to the words.
    pub(in crate::chat) fn changed(&mut self) {
        self.changes = self.changes.wrapping_add(1);
    }

    /// Looks afresh at the next look, as when the focus comes back.
    pub(in crate::chat) fn forget(&mut self) {
        self.looked = None;
    }

    pub(in crate::chat) fn is_open(&self) -> bool {
        self.shown.is_some()
    }

    /// Whether the open list has a row the keys are on.
    fn has_row(&self) -> bool {
        self.shown
            .as_ref()
            .is_some_and(|shown| shown.highlighted.is_some())
    }

    /// The trigger that the character `of` opens, if the box has one.
    fn trigger_of(&self, of: char) -> Option<usize> {
        self.triggers
            .iter()
            .position(|trigger| trigger.character == of)
    }
}

/// A key the list takes while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::chat) enum ListKey {
    Up,
    Down,
    PageUp,
    PageDown,
}

impl PromptInputState {
    /// Adds `trigger`, a character that opens a list of suggestions as it
    /// is typed, in place of one on the same character.
    pub fn trigger(mut self, trigger: PromptTrigger) -> Self {
        self.suggest_mut().add(trigger);
        self
    }

    /// Adds or replaces a trigger once the box is made, as when the people
    /// who can be mentioned change; the list open on it closes.
    pub fn set_trigger(&mut self, trigger: PromptTrigger, cx: &mut Context<Self>) {
        let character = trigger.character;
        if self
            .suggest()
            .shown
            .as_ref()
            .is_some_and(|shown| self.suggest().triggers[shown.trigger].character == character)
        {
            self.close_suggestions(cx);
        }
        self.suggest_mut().add(trigger);
        self.suggest_mut().forget();
        self.look(cx);
        cx.notify();
    }

    /// Takes the trigger on `character` away, closing the list if one is
    /// open; whether there was one.
    pub fn remove_trigger(&mut self, character: char, cx: &mut Context<Self>) -> bool {
        let Some(at) = self.suggest().trigger_of(character) else {
            return false;
        };
        self.close_suggestions(cx);
        self.suggest_mut().triggers.remove(at);
        cx.notify();
        true
    }

    /// Answers [`PromptInputEvent::Suggest`]: the list open on `trigger`
    /// shows `suggestions`, best first, if `query` is still what is typed
    /// after it. Whether they are shown; an answer for a query no longer
    /// typed is not.
    pub fn set_suggestions(
        &mut self,
        trigger: char,
        query: &str,
        suggestions: impl IntoIterator<Item = PromptSuggestion>,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(index) = self.suggest().trigger_of(trigger) else {
            return false;
        };
        let Some(shown) = self.suggest_mut().shown.as_mut() else {
            return false;
        };
        if shown.trigger != index || shown.query.as_ref() != query {
            return false;
        }
        shown.rows = suggestions.into_iter().collect();
        shown.waiting = false;
        shown.highlighted = (!shown.rows.is_empty()).then_some(0);
        self.suggest().scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.tell_count(cx);
        cx.notify();
        true
    }

    /// The list open now, if one is: its trigger's character and what is
    /// typed after it.
    pub fn suggesting(&self) -> Option<SuggestionQuery> {
        let suggest = self.suggest();
        let shown = suggest.shown.as_ref()?;
        Some(SuggestionQuery {
            trigger: suggest.triggers[shown.trigger].character,
            query: shown.query.clone(),
        })
    }

    /// Closes the list of suggestions, if one is open; it opens again as
    /// the person types another trigger.
    pub fn close_suggestions(&mut self, cx: &mut Context<Self>) {
        let start = self.suggest().shown.as_ref().map(|shown| shown.start);
        if start.is_some() {
            self.suggest_mut().dismissed = start;
            self.hide(cx);
        }
    }

    /// The mentions in the words now, in their order.
    pub fn mentions(&self, cx: &App) -> Vec<PromptMention> {
        self.field_ref(cx)
            .tokens()
            .iter()
            .filter_map(|span| {
                let token = span.token();
                Some(PromptMention {
                    trigger: token.text().chars().next()?,
                    value: token.id().clone(),
                    label: token.label().clone(),
                    range: span.range(),
                })
            })
            .collect()
    }

    /// Whether a list of suggestions is open with a row the keys are on.
    pub(in crate::chat) fn suggesting_row(&self) -> bool {
        self.suggest.has_row()
    }

    /// The suggestions' state.
    pub(super) fn suggest(&self) -> &Suggestions {
        &self.suggest
    }

    fn suggest_mut(&mut self) -> &mut Suggestions {
        &mut self.suggest
    }

    /// Looks at what is being typed, and opens, changes or closes the list
    /// for it. While an input method composes, the list stays as it is: a
    /// trigger it writes counts once it is written.
    pub(in crate::chat) fn look(&mut self, cx: &mut Context<Self>) {
        if self.suggest.triggers.is_empty() {
            return;
        }
        let field = self.field_ref(cx);
        if field.is_composing() {
            return;
        }
        let caret = field.cursor();
        let collapsed = field.selected_range().is_empty();
        let key = (caret, field.text().len(), self.suggest.changes, collapsed);
        if self.suggest.looked == Some(key) {
            return;
        }
        self.suggest.looked = Some(key);
        let text = field.value();
        let chips: Vec<Range<usize>> = field.tokens().iter().map(|span| span.range()).collect();
        let found = collapsed
            .then(|| typed(&text, caret, &chips, &self.suggest.triggers))
            .flatten();
        let Some(found) = found else {
            self.suggest.dismissed = None;
            self.hide(cx);
            return;
        };
        if self.suggest.dismissed == Some(found.start) {
            return;
        }
        let query: SharedString = text[found.query.clone()].to_owned().into();
        let same = self
            .suggest
            .shown
            .as_ref()
            .is_some_and(|shown| shown.trigger == found.trigger && shown.start == found.start);
        if same {
            let Some(shown) = self.suggest.shown.as_mut() else {
                return;
            };
            shown.end = found.end;
            if shown.query == query {
                return;
            }
            shown.query = query;
        } else {
            self.suggest.shown = Some(Shown {
                trigger: found.trigger,
                start: found.start,
                end: found.end,
                query,
                rows: Rc::from(Vec::new()),
                highlighted: None,
                waiting: false,
                told: None,
            });
            self.suggest.dropped.set(true, cx);
        }
        self.refresh(cx);
        cx.notify();
    }

    /// Fills the list for what is typed now: from the trigger's own list,
    /// or by asking the app.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.suggest.shown.as_mut() else {
            return;
        };
        let trigger = &self.suggest.triggers[shown.trigger];
        if trigger.asynchronous {
            // What was shown for what was typed before stays until the
            // answer comes: it is still a list to take from.
            shown.waiting = true;
            let asked = SuggestionQuery {
                trigger: trigger.character,
                query: shown.query.clone(),
            };
            cx.emit(PromptInputEvent::Suggest(asked));
            return;
        }
        shown.rows = ranked(&trigger.items, &shown.query);
        shown.highlighted = (!shown.rows.is_empty()).then_some(0);
        self.suggest.scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.tell_count(cx);
    }

    /// Tells a screen reader how many suggestions there are, when that
    /// changed.
    fn tell_count(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = self.suggest.shown.as_mut() else {
            return;
        };
        let count = shown.rows.len();
        if shown.told == Some(count) {
            return;
        }
        shown.told = Some(count);
        let words = match count {
            0 => ui_text!("prompt.no_matches"),
            1 => ui_text!("prompt.one_suggestion"),
            count => ui_text!("prompt.suggestions", count = count),
        };
        self.announce(words, cx);
    }

    /// Closes the list, with nothing remembered.
    fn hide(&mut self, cx: &mut Context<Self>) {
        if self.suggest.shown.take().is_some() {
            self.suggest.dropped.set(false, cx);
            cx.notify();
        }
    }

    /// The words lost the focus: the list closes, to open again when they
    /// have it back.
    pub(in crate::chat) fn blurred(&mut self, cx: &mut Context<Self>) {
        self.hide(cx);
        self.suggest.forget();
    }

    /// Escape, or a press outside the list and the box: the list closes and
    /// stays closed while the word is typed.
    pub(in crate::chat) fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.close_suggestions(cx);
    }

    /// Up, Down, Page Up or Page Down while the list is open. Whether it
    /// took the key.
    pub(in crate::chat) fn list_key(&mut self, key: ListKey, cx: &mut Context<Self>) -> bool {
        let Some(shown) = self.suggest.shown.as_mut() else {
            return false;
        };
        let count = shown.rows.len();
        if count == 0 {
            // Nothing to move along, and no caret to move either.
            return true;
        }
        let page = self.suggest.triggers[shown.trigger].rows;
        let last = count - 1;
        let at = shown.highlighted;
        let to = match (key, at) {
            (ListKey::Down, None) | (ListKey::PageDown, None) => 0,
            (ListKey::Up, None) | (ListKey::PageUp, None) => last,
            (ListKey::Down, Some(at)) => (at + 1) % count,
            (ListKey::Up, Some(at)) => at.checked_sub(1).unwrap_or(last),
            (ListKey::PageDown, Some(at)) => (at + page).min(last),
            (ListKey::PageUp, Some(at)) => at.saturating_sub(page),
        };
        if at != Some(to) {
            shown.highlighted = Some(to);
            self.suggest
                .scroll
                .scroll_to_item(to, ScrollStrategy::Nearest);
            // The list cannot be the field's active descendant (it is not
            // inside the field), so the row the keys are on is told.
            let said = shown.rows[to].said();
            self.announce(said, cx);
            cx.notify();
        }
        true
    }

    /// The pointer is over the row `row`.
    pub(super) fn hover_row(&mut self, row: usize, cx: &mut Context<Self>) {
        if let Some(shown) = self.suggest.shown.as_mut()
            && row < shown.rows.len()
            && shown.highlighted != Some(row)
        {
            shown.highlighted = Some(row);
            cx.notify();
        }
    }

    /// Enter or Tab while the list is open: takes the suggestion the keys
    /// are on, or, with none to take, closes the list. Never sends.
    pub(in crate::chat) fn take_highlighted(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self
            .suggest
            .shown
            .as_ref()
            .and_then(|shown| shown.highlighted)
        {
            Some(row) => self.take(row, window, cx),
            None => self.dismiss(cx),
        }
    }

    /// Takes the suggestion on the row `row`: a command's text, a command
    /// run, or a mention's chip, in place of what was typed.
    pub(super) fn take(&mut self, row: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = self.suggest.shown.as_ref() else {
            return;
        };
        let Some(item) = shown.rows.get(row).cloned() else {
            return;
        };
        let (start, end) = (shown.start, shown.end);
        let trigger = &self.suggest.triggers[shown.trigger];
        let (character, kind) = (trigger.character, trigger.kind);
        self.hide(cx);
        let len = self.field_ref(cx).text().len();
        let range = start.min(len)..end.min(len);
        match kind {
            Kind::Commands if item.runs => {
                self.replace_range(range, "", window, cx);
                self.announce(ui_text!("prompt.chose", name = item.label.clone()), cx);
                cx.emit(PromptInputEvent::Command(PromptCommand {
                    trigger: character,
                    value: item.value.clone(),
                    label: item.label.clone(),
                }));
            }
            Kind::Commands => {
                let text = item.insert.clone().unwrap_or_else(|| {
                    if item.label.starts_with(character) {
                        format!("{} ", item.label).into()
                    } else {
                        format!("{character}{} ", item.label).into()
                    }
                });
                self.replace_range(range, text, window, cx);
                // A command's text that ends without a space would open its
                // own list again.
                self.suggest.dismissed = Some(start);
                self.announce(ui_text!("prompt.inserted", name = item.label.clone()), cx);
            }
            Kind::Mentions => {
                self.put_mention(range, character, &item, window, cx);
                self.announce(ui_text!("prompt.mentioned", name = item.label.clone()), cx);
            }
        }
        cx.notify();
    }

    /// Writes a chip for `item` over `range`, and a space after it unless
    /// one follows, with the caret after that.
    fn put_mention(
        &mut self,
        range: Range<usize>,
        character: char,
        item: &PromptSuggestion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text: SharedString = format!("{character}{}", item.label).into();
        let id = if item.value.trim().is_empty() {
            item.label.clone()
        } else {
            item.value.clone()
        };
        let token = InlineToken::new(id, text.clone()).with_label(item.label.clone());
        self.field().clone().update(cx, |field, cx| {
            if field
                .replace_range_with_token(range.clone(), token, window, cx)
                .is_err()
            {
                // A chip the field cannot take (in a composition, say) is
                // written as its text.
                field.set_selected_range(range.clone(), cx);
                field.replace(text.clone(), window, cx);
            }
            let after = field.cursor();
            let words = field.value();
            match words.get(after..).and_then(|rest| rest.chars().next()) {
                Some(space) if space.is_whitespace() => {
                    let past = after + space.len_utf8();
                    field.set_selected_range(past..past, cx);
                }
                _ => field.insert(" ", window, cx),
            }
        });
    }

    /// The mentions of the words, as chips: for a prompt sent, those in
    /// `kept` (the part of the words sent), shifted to start with it.
    pub(in crate::chat) fn sent_mentions(
        &self,
        kept: Range<usize>,
        cx: &App,
    ) -> Vec<PromptMention> {
        self.mentions(cx)
            .into_iter()
            .filter(|mention| kept.start <= mention.range.start && mention.range.end <= kept.end)
            .map(|mut mention| {
                mention.range = mention.range.start - kept.start..mention.range.end - kept.start;
                mention
            })
            .collect()
    }

    /// `text`, with `mentions` as chips, for the field to take whole.
    pub(in crate::chat) fn with_chips(
        text: SharedString,
        mentions: &[PromptMention],
    ) -> InputContent {
        let mut content = InputContent::new(text.clone());
        for mention in mentions {
            let Some(written) = text.get(mention.range.clone()) else {
                continue;
            };
            let id = if mention.value.trim().is_empty() {
                mention.label.clone()
            } else {
                mention.value.clone()
            };
            let token = InlineToken::new(id, written.to_owned()).with_label(mention.label.clone());
            if let Ok(with) = content.clone().with_token(mention.range.clone(), token) {
                content = with;
            }
        }
        content
    }
}

impl Suggestions {
    fn add(&mut self, trigger: PromptTrigger) {
        match self.trigger_of(trigger.character) {
            Some(at) => self.triggers[at] = trigger,
            None => self.triggers.push(trigger),
        }
    }
}
