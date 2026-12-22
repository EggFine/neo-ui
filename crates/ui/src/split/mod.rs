// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A view split into panes that the user resizes: side by side
//! ([`SplitAxis::Horizontal`]) or one over another
//! ([`SplitAxis::Vertical`]), with a divider between each two.
//!
//! [`SplitState`] keeps the panes, each a [`SplitPane`]: how large it
//! starts, how small and how large it may get, whether it can be collapsed,
//! and what it does when the split itself grows or shrinks. [`Split`] draws
//! them, given what each pane shows. The app keeps the state, reads its
//! sizes to save them with a document and sets them to restore them, and
//! hears a [`SplitEvent`] as the user moves a divider: `Resizing` while a
//! drag is under way, `Resized` once it is done.
//!
//! - **The pointer.** A divider is a hairline with a band
//!   (`neo_look::SPLIT_GRIP`) laid over it that the pointer takes it by,
//!   under a resize cursor; the band shows a bar in the accent under the
//!   pointer and while dragged, drawn over the panes, so nothing moves when
//!   it shows. A drag moves the divider between the two panes beside it,
//!   each kept between its least and most size. Pressing a divider leaves
//!   the focus where it was.
//! - **Collapsing.** A collapsible pane dragged past half its least size
//!   snaps shut, its room going to the pane beside it, and a drag back out
//!   past that opens it at its least size (as Visual Studio Code's panels
//!   do). A double click on its divider, or Enter there, shuts it, or opens
//!   it again at the size it had (as a macOS split view's double click
//!   does); it glides there, unless the look asks for less motion. A
//!   collapsed pane keeps its divider, and its content is not drawn, so Tab
//!   does not reach into it.
//! - **The keyboard.** Each divider is a stop for Tab, between the panes it
//!   divides; with the keyboard's focus it shows the same bar, solid, in the
//!   focus line's colour, the one mark of the focus. The arrow keys along
//!   the split move it by
//!   `neo_look::SPLIT_STEP`, with Shift by `SPLIT_STEP_LARGE`; Home and End
//!   take its pane to its least and its most size; Enter collapses or opens
//!   the pane it can. Its pane is the one it collapses, else the one beside
//!   it that keeps its size, else the one before it.
//! - **A screen reader** meets each divider as a splitter across the split
//!   (vertical between panes side by side), whose value is the size of its
//!   pane as a percentage of the split ("Collapsed" while shut), and which
//!   Increment, Decrement and a value set move. It is called after its pane
//!   when the pane has a name ([`Split::named_pane`]): "Resize Slides".
//! - **The window resized.** A pane keeps its size ([`PaneResize::Keep`],
//!   the default) while a pane that grows ([`SplitPane::grows`]) can take
//!   the change: mark the main pane to grow, and the side panes keep their
//!   widths. With no pane marked, every pane takes its part, in proportion
//!   to its size, so the split keeps its proportions. Panes past their least
//!   or most size pass the rest of the change on to the others.
//!
//! ```ignore
//! use neo_ui::split::{Split, SplitAxis, SplitEvent, SplitPane, SplitState};
//!
//! // Made once, in the view's constructor.
//! let panes = cx.new(|_| {
//!     SplitState::new(SplitAxis::Horizontal)
//!         .pane(SplitPane::new().size(px(220.)).min(px(140.)).max(px(420.)).collapsible(true))
//!         .pane(SplitPane::new().min(px(320.)).grows())
//! });
//! cx.subscribe(&panes, |this, panes, event, cx| {
//!     if let SplitEvent::Resized { .. } = event {
//!         this.document.slide_pane = panes.read(cx).open_size(0);
//!     }
//! })
//! .detach();
//!
//! // In render.
//! Split::new("slides-split", &self.panes)
//!     .named_pane("Slides", self.thumbnails.clone())
//!     .named_pane("Slide", self.canvas.clone())
//! ```

mod element;
mod state;
#[cfg(test)]
mod tests;

pub use element::Split;
pub use state::{PaneResize, SplitAxis, SplitEvent, SplitPane, SplitState};
