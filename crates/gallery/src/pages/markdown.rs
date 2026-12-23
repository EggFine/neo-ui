// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Markdown: a text written already, and a reply that comes in a few words
//! at a time.

use std::time::Duration;

use gpui_kit::component::v_flex;
use gpui_kit::*;
use neo_ui::markdown::{Markdown, MarkdownState};
use neo_ui::{Button, Toast};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

/// The reply "Simulate a reply" writes, a few characters at a time.
const REPLY: &str = "好的，下面是把一段回复一点点显示出来的做法：

1. 新建一个 `MarkdownState`，交给 `Markdown::stream` 去画。
2. 每收到一段文字就 `push` 进去，不用自己攒。
3. 全部写完了调用 `finish`。

```rust
let reply = cx.new(MarkdownState::new);
reply.update(cx, |reply, cx| reply.push(piece, cx));
reply.update(cx, |reply, cx| reply.finish(cx));
```

| 方法 | 什么时候调用 |
| --- | --- |
| `push` | 每来一段文字 |
| `finish` | 回复写完了 |

还没写完的代码块、列表和表格，也会先按代码块、列表和表格显示。
";

/// How many characters come at a time, and how often: about as fast as a
/// model writes.
const PIECE: usize = 3;
const EVERY: Duration = Duration::from_millis(40);

impl Gallery {
    pub(super) fn markdown_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "markdown_static",
                include_str!("samples/markdown_static.rs"),
                include!("samples/markdown_static.rs"),
            ),
            Sample::new(
                "markdown_stream",
                include_str!("samples/markdown_stream.rs"),
                include!("samples/markdown_stream.rs"),
            ),
        ]
    }

    /// Writes [`REPLY`] into `self.reply` again, a few characters at a time,
    /// as a model would.
    pub(crate) fn simulate_reply(&mut self, cx: &mut Context<Self>) {
        if self.replying {
            return;
        }
        self.replying = true;
        self.reply.update(cx, |reply, cx| reply.clear(cx));
        cx.spawn(async move |this, cx| {
            let chars: Vec<char> = REPLY.chars().collect();
            for piece in chars.chunks(PIECE) {
                cx.background_executor().timer(EVERY).await;
                let piece: String = piece.iter().collect();
                let pushed = this.update(cx, |this, cx| {
                    this.reply.update(cx, |reply, cx| reply.push(&piece, cx));
                });
                if pushed.is_err() {
                    return;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.reply.update(cx, |reply, cx| reply.finish(cx));
                this.replying = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

/// The reply's state, empty until "Simulate a reply" writes it.
pub(crate) fn new_reply(cx: &mut App) -> Entity<MarkdownState> {
    cx.new(MarkdownState::new)
}
