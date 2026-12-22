// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A whole conversation, scrolled: [`ChatList`] draws the messages in
//! view of the many a [`ChatListState`] counts, follows the newest as it
//! comes, and offers a way back to it when the person reads further up.

mod element;
mod state;
#[cfg(test)]
mod tests;

pub use element::ChatList;
pub use state::ChatListState;
