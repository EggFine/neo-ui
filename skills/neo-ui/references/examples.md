# neo-ui examples

The gallery's samples (`crates/gallery/src/pages/samples/`), which the gallery compiles and draws. Each is one expression inside a view's `render`; `self.<field>` is the view's state. The imports are listed once per page; in an app, `use gpui_kit::*;` and `use neo_ui::prelude::*;` cover them, and the words a sample writes out come from the app's own locale files instead.

## `crates/gallery/src/pages/ai_sidebar.rs`

```rust
use std::time::Duration;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, HEADING, card, radius_lg};
use neo_ui::chat::{ApprovalCard, ApprovalChoice, ChatAction, ChatAvatar, ChatList, ChatListState, ChatMessage, ChatRole, PromptInput, PromptInputEvent, PromptInputState, PromptSuggestion, PromptTrigger, ToolCall, ToolCallStatus};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, DropdownMenu as _, MenuItem, Toast};
```

### `ai_sidebar`: Beside a document (page `ai_sidebar`)

Everything fits the narrow column: a long word or link breaks, a code block puts its copy button over its code, and the row under the box wraps.

State: `ai_sidebar: pages::ai_sidebar::SidebarDemo`.

```rust
// An AI sidebar 340 pixels wide beside the document it talks about: the
// conversation scrolls over the prompt box. Every part of the chat fits the
// narrow column: bubbles, a code block's copy button over its code, what
// goes with the prompt at the top of the box, the row of tools (which wraps
// when it must) and the list of commands under /.
rounded(cx)
    .child(document(cx))
    .child(
        v_flex()
            .w(px(SIDEBAR))
            .flex_none()
            .h_full()
            .border_l_1()
            .border_color(cx.theme().border)
            .bg(cx.theme().background)
            .child(header(cx))
            .child(div().flex_1().min_h_0().child(conversation(&self.ai_sidebar)))
            .child(
                div().flex_none().p_3().child(
                    PromptInput::new(&self.ai_sidebar.prompt)
                        .accessibility_label("给 AI 助手发消息")
                        .running(self.ai_sidebar.log.read(cx).replying)
                        // What goes with the prompt, in sight before it is sent.
                        .context(scope_picker(&self.ai_sidebar.log, cx))
                        .context({
                            let log = self.ai_sidebar.log.clone();
                            Button::new("ai-sidebar-answer-only")
                                .ghost()
                                .small()
                                .icon(IconName::BookOpen)
                                .label("只回答")
                                .tooltip("只回答，不改文档")
                                .selected(self.ai_sidebar.log.read(cx).answer_only)
                                .on_click(move |_, _, cx| toggle_answer_only(&log, cx))
                        })
                        .attach_button(true)
                        .tool(
                            Button::new("ai-sidebar-model")
                                .ghost()
                                .small()
                                .label("Claude Opus 5.6")
                                .caret(),
                        )

                ),
            ),
    )
```

## `crates/gallery/src/pages/chat.rs`

```rust
use std::time::Duration;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_ui::chat::{ApprovalCard, ApprovalChoice, ChatAction, ChatAvatar, ChatMessage, ChatRole, ToolCall, ToolCallStatus};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, Toast};
```

### `chat_actions`: The app's own actions (page `chat`)

Under the newest reply they stand after copy and retry, here with a label for Undo this change; on an older message each is an icon in its toolbar, named by its label. Undo turns gray once it is done.

State: `chat_undone: bool`.

```rust
// The app's own actions on a message, after its copy and retry. Under the
// newest reply they are in the row that is always in sight, with a label
// where the action matters; on an older message each is an icon in the
// toolbar that shows under the pointer or with the focus.
{
    let undone = self.chat_undone;
    let said = |what: &'static str| {
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            Toast::info(what).show(window, cx);
        }
    };
    v_flex()
        .w_full()
        .child(
            ChatMessage::new("actions-older", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("助手")
                .time("10:02")
                .text("把标题改成了“第二季度经营情况”。")
                .copy_text("把标题改成了“第二季度经营情况”。")
                .action(
                    ChatAction::new("undo", IconName::Undo2, "撤销这次修改")
                        .on_click(said("撤销：应用在这里撤回标题的修改")),
                ),
        )
        .child(
            ChatMessage::new("actions-latest", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("助手")
                .time("10:03")
                .markdown("改了 3 处：第二段缩短了一半，两个错别字也改好了。")
                .copy_text("改了 3 处：第二段缩短了一半，两个错别字也改好了。")
                .on_retry(said("重试：应用在这里重新请求这条回复"))
                .action(
                    ChatAction::new("undo", IconName::Undo2, "撤销这次修改")
                        .show_label(true)
                        .disabled(undone)
                        .tooltip(if undone {
                            "这次修改已经撤销了"
                        } else {
                            "一次撤回这条回答改的 3 处"
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.chat_undone = true;
                            Toast::info("已撤销这次修改").show(window, cx);
                            cx.notify();
                        })),
                )
                .action(
                    ChatAction::new("good", IconName::ThumbsUp, "回答得好")
                        .on_click(said("谢谢反馈")),
                )
                .latest(true),
        )
}
```

### `chat_approval`: Asking before it acts (page `chat`)

The card says what will be done and sent where. A press answers it once, and it then says what was chosen; Ask again brings a new one, which takes the keyboard's focus as it appears.

State: `approval_round: u64`, `approval: Option<neo_ui::chat::ApprovalChoice>`.

```rust
// A question in the conversation before the assistant does something that
// needs a yes: what will be done and sent where, and three answers. A press
// decides it once; the card then says what was chosen. A new question takes
// the keyboard's focus as it appears, and a screen reader hears it at once.
v_flex()
    .w_full()
    .gap_3()
    .child(h_flex().child(
        Button::new("approval-again")
            .label("再问一次")
            .on_click(cx.listener(|this, _, _, cx| {
                this.approval = None;
                this.approval_round += 1;
                cx.notify();
            })),
    ))
    .child(
        ChatMessage::new("approval-answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("助手")
            .time("10:06")
            .text("要查最新的数据，得用网上的搜索工具。")
            .child(
                div().pt_2().child(
                    ApprovalCard::new(
                        ("approval", self.approval_round),
                        "把选中的 3 段发给 example.com 的搜索工具",
                    )
                    .description("search_web：文字会发到 example.com，并在那里保存 30 天。")
                    .decided(self.approval)
                    .focus_on_appear(self.approval_round > 0)
                    .on_decide(cx.listener(|this, choice: &ApprovalChoice, window, cx| {
                        this.approval = Some(*choice);
                        let said = match choice {
                            ApprovalChoice::Deny => "没有发送",
                            _ => "应用在这里调用工具",
                        };
                        Toast::info(said).show(window, cx);
                        cx.notify();
                    })),
                ),
            ),
    )
    .child(
        // One answered earlier, as the conversation's history keeps it.
        ApprovalCard::new("approval-earlier", "把整篇文档发给 example.com 的翻译工具")
            .decided(Some(ApprovalChoice::Deny)),
    )
```

### `chat_conversation`: A conversation (page `chat`)

Point at a message, or Tab into it, to see its actions; the newest reply always shows them. A continued message leaves out its avatar and name.

```rust
// A short conversation: the person's words on the right, the replies across
// the column, a note about the conversation and a reply that failed. Each
// action here only says what it would do.
{
    let answer = r#"把每一段文字推进 `MarkdownState`，再交给消息画出来：

~~~rust
let reply = cx.new(MarkdownState::new);
reply.update(cx, |reply, cx| reply.push(piece, cx));
~~~

全部写完了调用 `finish`。"#;
    let said = |what: &'static str| {
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            Toast::info(what).show(window, cx);
        }
    };
    v_flex()
        .w_full()
        .child(
            ChatMessage::new("chat-ask", ChatRole::User)
                .text("怎么让回复一边生成一边显示？")
                .time("9:41")
                .full_time("2026年12月22日 星期二 9:41")
                .copy_text("怎么让回复一边生成一边显示？")
                .on_copied(|_, window, cx| Toast::info("已复制问题").show(window, cx))
                .on_edit(said("编辑：应用在这里换上自己的输入框")),
        )
        .child(
            ChatMessage::new("chat-answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("助手")
                .time("9:41")
                .markdown(answer),
        )
        .child(
            // From the same sender just after: no avatar, name or time. The
            // last of the run has the actions, in a small toolbar over its
            // top right while the pointer is on it or Tab reaches it.
            ChatMessage::new("chat-answer-more", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .continued(true)
                .text("中途要停，不再推送就是了，已经推送的字会留着。")
                .copy_text(answer)
                .on_copied(|_, window, cx| Toast::info("已复制回复").show(window, cx))
                .on_retry(said("重试：应用在这里重新请求这条回复")),
        )
        .child(
            ChatMessage::new("chat-note", ChatRole::System)
                .text("已换用更快的模型")
                .time("9:42"),
        )
        .child(
            ChatMessage::new("chat-failed", ChatRole::Error)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("助手")
                .time("9:42")
                .text("模型正忙，这条回复没能完成。")
                .on_retry(said("重试：应用在这里重新请求这条回复")),
        )
}
```

### `chat_stream`: A reply being written (page `chat`)

While it is written it says so and holds back its actions; when it is done, a screen reader hears it once.

State: `chat_reply: Entity<MarkdownState>`, `chat_replying: bool`.

```rust
// A reply coming in: `stream_chat_reply` pushes each piece into
// `self.chat_reply` and finishes it at the end. While it is written the
// message says so and holds back its actions; when it is done, a screen
// reader hears it once.
v_flex()
    .w_full()
    .items_start()
    .gap_3()
    .child(
        Button::new("chat-simulate")
            .label(if self.chat_replying {
                "正在回复…"
            } else {
                "模拟回复"
            })
            .disabled(self.chat_replying)
            .on_click(cx.listener(|this, _, _, cx| this.stream_chat_reply(cx))),
    )
    .child(
        ChatMessage::new("chat-streamed", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("助手")
            .reply(&self.chat_reply)
            // Thinking, before its first words: being written all the same.
            .streaming(self.chat_replying)
            .copy_text(self.chat_reply.read(cx).text().to_string())
            .on_copied(|_, window, cx| Toast::info("已复制回复").show(window, cx))
            .on_retry(cx.listener(|this, _, _, cx| this.stream_chat_reply(cx)))
            .latest(true),
    )
```

### `chat_tool_calls`: What the assistant did with its tools (page `chat`)

Each call is one small line over the reply, with a spinner while it runs, a check when it is done, or a cross and why when it failed. Press one with details, or Enter or Space on it, to open it; press the button to run the edit again.

State: `tool_running: bool`.

```rust
// What the AI did with its tools while it answered, each on one compact line
// over its reply: under way, done, or failed and why. One with details opens
// under the pointer, Enter or Space, and a screen reader hears once when one
// it saw running ends.
v_flex()
    .w_full()
    .gap_3()
    .child(h_flex().child(
        Button::new("tool-run")
            .label(if self.tool_running {
                "正在修改…"
            } else {
                "再改一次"
            })
            .disabled(self.tool_running)
            .on_click(cx.listener(|this, _, _, cx| this.run_tool_demo(cx))),
    ))
    .child(
        ChatMessage::new("tools-answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("助手")
            .time("10:05")
            // What it did with its tools, over what it says.
            .tool_call(
                ToolCall::new("tool-read", "读取了第 2 节")
                    .icon(IconName::FileSearch)
                    .status(ToolCallStatus::Done)
                    .details("read_section({\"section\": 2})\n→ 3 段，412 字"),
            )
            .tool_call(
                ToolCall::new("tool-edit", "修改了 3 处")
                    .icon(IconName::FilePenLine)
                    .status(if self.tool_running {
                        ToolCallStatus::Running
                    } else {
                        ToolCallStatus::Done
                    })
                    .details("replace_text({\"paragraph\": 2, \"edits\": 3})"),
            )
            .tool_call(
                ToolCall::new("tool-web", "打开 example.com 上的报告")
                    .icon(IconName::Globe)
                    .status(ToolCallStatus::failed("侧栏里的助手不能上网")),
            )
            .markdown("第二段改短了一半，两个错别字也改好了。")
            .latest(true),
    )
```

## `crates/gallery/src/pages/chat_list.rs`

```rust
use std::time::Duration;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::radius_lg;
use neo_ui::chat::{ChatAvatar, ChatList, ChatListState, ChatMessage, ChatRole};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, EmptyState};
```

### `chat_list`: A long conversation (page `chat_list`)

Stream a reply, then scroll up while it is written and add a message: the list stays where you are, and the round button counts what came. Older messages load as the top comes near.

State: `chat_log: Entity<pages::chat_list::ChatLog>`, `chat_list: Entity<neo_ui::chat::ChatListState>`.

```rust
// A conversation of a few hundred messages: only those in view are built.
// It follows the newest; scroll up and it stays put, with a button back to
// the newest that counts what came. Older messages load near the top.
v_flex()
    .w_full()
    .gap_3()
    .child(
        h_flex()
            .gap_2()
            .flex_wrap()
            .child(
                Button::new("chat-list-stream")
                    .label(if self.chat_log.read(cx).streaming {
                        "正在回复…"
                    } else {
                        "流式生成一条长回复"
                    })
                    .disabled(self.chat_log.read(cx).streaming)
                    .on_click(cx.listener(|this, _, _, cx| this.stream_chat_list_reply(cx))),
            )
            .child(
                Button::new("chat-list-add")
                    .label("来一条新消息")
                    .on_click(cx.listener(|this, _, _, cx| this.add_chat_line(cx))),
            ),
    )
    .child(
        div()
            .w_full()
            .h(px(440.))
            .rounded(radius_lg(cx))
            .border_1()
            .border_color(cx.theme().border)
            .overflow_hidden()
            .child(
                ChatList::new("chat-list", &self.chat_list, {
                    let log = self.chat_log.clone();
                    move |ix, _, cx| {
                        let log = log.read(cx);
                        let line = &log.lines[ix];
                        // A run from one sender shows who once.
                        let continued = ix > 0 && log.lines[ix - 1].role == line.role;
                        let message = ChatMessage::new(("chat-list", line.id), line.role)
                            .time(line.time.clone())
                            .continued(continued);
                        match line.role {
                            ChatRole::Assistant if line.streamed => message
                                .avatar(ChatAvatar::icon(IconName::Bot))
                                .name("助手")
                                .reply(&log.reply)
                                .copy_text(log.reply.read(cx).text().to_string())
                                .latest(ix + 1 == log.lines.len()),
                            ChatRole::Assistant => message
                                .avatar(ChatAvatar::icon(IconName::Bot))
                                .name("助手")
                                .copy_text(line.text.clone())
                                .markdown(line.text.clone()),
                            _ => message.text(line.text.clone()),
                        }
                    }
                })
                .empty(
                    EmptyState::new("还没有消息")
                        .icon(IconName::MessagesSquare)
                        .description("问点什么，对话就从这里开始。"),
                )
                .on_reach_top({
                    let this = cx.weak_entity();
                    move |_, cx| {
                        let _ = this.update(cx, |this, cx| this.load_older_chat(cx));
                    }
                }),
            ),
    )
```

## `crates/gallery/src/pages/feedback.rs`

```rust
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{radius_lg, radius_sm};
use neo_ui::{Button, Dialog, DialogFooter, Input, Skeleton, SkeletonGroup, Spinner, Switch, Toast, field, fields};
```

### `dialog_choice`: A choice (page `dialog`)

The destructive answer stands apart at the start. Enter picks none of the answers when they weigh the same.

State: `answer: SharedString`.

```rust
h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("leave-open")
            .label("关闭文档…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let answer = |id: &'static str, said: &'static str| {
                        let view = view.clone();
                        Button::new(id).small().label(said).on_click(
                            move |_, window, cx| {
                                Dialog::close(window, cx);
                                let _ = view.update(cx, |this, cx| {
                                    this.answer = said.into();
                                    cx.notify();
                                });
                            },
                        )
                    };
                    dialog
                        .title("要保存对“年度总结”的更改吗？")
                        .description("不保存的话，这次的更改会丢失。")
                        .w(rems(28.))
                        // The answers weigh the same: Enter picks none.
                        .on_ok(|_, _, _| false)
                        .footer(
                            DialogFooter::new()
                                .divided()
                                .start(answer("leave-discard", "不保存").danger())
                                .cancel("leave-cancel")
                                .child(answer("leave-save", "保存").primary()),
                        )
                });
            })),
    )
    .when(!self.answer.is_empty(), |row| {
        row.child(format!("选了：{}", self.answer))
    })
```

### `dialog_fields`: Fields with labels (page `dialog`)

What a dialog holds starts as far under its title in every dialog, so a label at the top reads as the first field's, not as a line under the title.

State: `shared_with: SharedString`.

```rust
h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("share-open")
            .label("共享相册…")
            .on_click(cx.listener(|this, _, window, cx| {
                let (to, note) = (this.share_to.clone(), this.share_note.clone());
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let (to_value, view) = (to.clone(), view.clone());
                    let send = Button::new("share-send")
                        .primary()
                        .label("共享")
                        .on_click(move |_, window, cx| {
                            let who = to_value.read(cx).value().trim().to_string();
                            if who.is_empty() {
                                return;
                            }
                            let _ = view.update(cx, |this, cx| {
                                this.shared_with = who.into();
                                cx.notify();
                            });
                            Dialog::close(window, cx);
                        });
                    dialog
                        .title("共享“春游”")
                        .w(rems(28.))
                        // A label at the top stands as far under the title
                        // as a field without one would.
                        .child(
                            fields()
                                .child(field().label("共享给").control(Input::new(&to)))
                                .child(
                                    field()
                                        .label("附言")
                                        .control(Input::new(&note))
                                        .description("对方打开相册时会看到。"),
                                ),
                        )
                        .footer(DialogFooter::new().cancel("share-cancel").child(send))
                });
                this.share_to.update(cx, |state, cx| state.focus(window, cx));
            })),
    )
    .when(!self.shared_with.is_empty(), |row| {
        row.child(format!("已共享给：{}", self.shared_with))
    })
```

### `dialog_form`: A short form (page `dialog`)

Make the input's state before opening; the dialog reads it each time it draws. DialogFooter puts Cancel before the answer.

State: `album: SharedString`.

```rust
h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("rename-open")
            .label("重命名…")
            .on_click(cx.listener(|this, _, window, cx| {
                // Made before it opens: the dialog only reads it.
                let name = this.album_name.clone();
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let (name, view) = (name.clone(), view.clone());
                    let field = Input::new(&name);
                    let save = Button::new("rename-save")
                        .primary()
                        .label("保存")
                        .on_click(move |_, window, cx| {
                            let next = name.read(cx).value().trim().to_string();
                            if next.is_empty() {
                                return;
                            }
                            let _ = view.update(cx, |this, cx| {
                                this.album = next.into();
                                cx.notify();
                            });
                            Dialog::close(window, cx);
                        });
                    dialog
                        .title("重命名相册")
                        .w(rems(26.))
                        .child(field)
                        .footer(DialogFooter::new().cancel("rename-cancel").child(save))
                });
                this.album_name.update(cx, |state, cx| state.focus(window, cx));
            })),
    )
    .child(format!("相册：{}", self.album))
```

### `skeleton_card`: Shapes of a card (page `skeleton`)

Size and round each shape like what it stands for. The group says "Loading" once for all of them.

```rust
// Shaped like a profile card: its picture, its name, a line under it.
SkeletonGroup::new("profile-loading")
    .flex_row()
    .items_center()
    .gap_3()
    .w(rems(20.))
    .child(
        Skeleton::new()
            .size_12()
            .flex_shrink_0()
            .rounded(radius_lg(cx)),
    )
    .child(
        v_flex()
            .flex_1()
            .gap_1p5()
            .child(Skeleton::new().h_3p5().w_32().rounded(radius_sm(cx)))
            .child(Skeleton::new().h_3().w_24().rounded(radius_sm(cx))),
    )
```

### `skeleton_rows`: Rows (page `skeleton`)

Make the placeholders as tall as the rows that replace them, so the page does not move when they arrive.

State: `rows_loading: bool`.

```rust
v_flex()
    .w(rems(26.))
    .gap_3()
    .child(
        Switch::new("rows-loading")
            .label("正在加载")
            .checked(self.rows_loading)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.rows_loading = *on;
                cx.notify();
            })),
    )
    .map(|column| {
        if self.rows_loading {
            // As tall as the rows that take its place.
            let rows = (0..3).map(|_| {
                Skeleton::new().h_11().rounded(radius_lg(cx))
            });
            column.child(
                SkeletonGroup::new("albums-loading")
                    .accessibility_label("正在加载相册")
                    .gap_2()
                    .children(rows),
            )
        } else {
            let rows = ["春游", "毕业旅行", "家里的猫"].map(|name| {
                h_flex()
                    .h_11()
                    .px_3()
                    .rounded(radius_lg(cx))
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(name)
            });
            column.child(v_flex().gap_2().children(rows))
        }
    })
```

### `spinner_label`: With a label (page `spinner`)

The label says what it waits for, in quieter text sized to the spinner. A screen reader hears the label; without one it hears "Loading".

```rust
v_flex()
    .gap_3()
    .child(Spinner::new("versions-loading").small().label("正在加载版本…"))
    .child(Spinner::new("upload-queued").xsmall().label("正在排队，前面还有 2 个"))
    .child(
        // A part of a page that loads by itself.
        h_flex()
            .h(rems(6.))
            .justify_center()
            .child(Spinner::new("page-loading").label("正在读取相册…")),
    )
```

### `spinner_sizes`: Sizes (page `spinner`)

Extra small and small go with captions and body text, the default with a part of a page, large with a whole page. Without a color it takes the text color around it.

```rust
h_flex()
    .items_center()
    .gap_6()
    .child(Spinner::new("spin-xs").xsmall())
    .child(Spinner::new("spin-sm").small())
    .child(Spinner::new("spin-md"))
    .child(Spinner::new("spin-lg").large())
    .child(Spinner::new("spin-accent").color(cx.theme().primary))
```

### `toast_action`: With an action (page `toast`)

A toast with an action stays until it is closed. The action runs once and closes the toast; .autohide(true) lets it go after a few seconds anyway.

State: `undone: usize`.

```rust
h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("toast-delete")
            .danger()
            .icon(IconName::Trash)
            .label("删除 3 张照片")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                // It stays until it is closed or undone; Undo runs once.
                Toast::success("已删除 3 张照片")
                    .action("撤销", move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.undone += 1;
                            cx.notify();
                        });
                    })
                    .show(window, cx);
            })),
    )
    .when(self.undone > 0, |row| {
        row.child(format!("已撤销 {} 次", self.undone))
    })
```

### `toast_kinds`: Four kinds (page `toast`)

Success, info, warning and error, each with its own icon. A title goes above the message when the message is the detail. Pushing the same toast again replaces the one still showing.

```rust
// Pushed onto the window: they show at its top right.
h_flex()
    .flex_wrap()
    .gap_2()
    .child(
        Button::new("toast-success")
            .label("成功")
            .on_click(|_, window, cx| {
                Toast::success("设置已保存").show(window, cx);
            }),
    )
    .child(
        Button::new("toast-info")
            .label("提示")
            .on_click(|_, window, cx| {
                Toast::info("有 3 个文件可以更新").show(window, cx);
            }),
    )
    .child(
        Button::new("toast-warning")
            .label("警告")
            .on_click(|_, window, cx| {
                Toast::warning("有 1 个文件没能复制").show(window, cx);
            }),
    )
    .child(
        Button::new("toast-error")
            .label("失败")
            .on_click(|_, window, cx| {
                Toast::error("磁盘空间不足，清理后再试一次。")
                    .title("没能导出")
                    .show(window, cx);
            }),
    )
```

## `crates/gallery/src/pages/grid.rs`

```rust
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_ui::grid::{AxisSizes, BorderStroke, BorderStyle, CellAlign, CellBorders, CellCommit, CellDecoration, CellKind, CellLook, CellVAlign, CellView, DataGrid, Direction, EditMode, FormulaReference, GridCell, GridDelegate, GridEvent, GridHit, GridRange, GridSelection, a1_cell, a1_column, a1_range, tsv};
```

### `grid_floats`: A chart and a picture over the cells (page `grid`)

The app's own things sit over the sheet, each pinned to a cell, as Excel's charts and pictures are. The first row and the first column are frozen:
- Scroll down or across: both move with the cells and go under the frozen row and column and under the headers, cut off at the freeze line.
- The chart keeps its size; the picture is pinned at two corners, so it stretches with the rows and columns between. Zoom with Ctrl+wheel and both grow with the cells.
- Click one to pick it, drag it to move it: where it is let go of, its top left is pinned to the cell there. A click on the cells lets it go.
- The wheel over either still scrolls the sheet.

State: `board: Entity<neo_ui::grid::DataGrid<pages::grid_board::Board>>`.

```rust
v_flex()
    .w_full()
    .gap_2()
    .child({
        // A press on the cells, not on an item (which takes its own), lets
        // the picked item go.
        let board = self.board.downgrade();
        div()
            .w_full()
            .h(rems(24.))
            .capture_any_mouse_down(move |_, _, cx| Board::pick(&board, None, cx))
            .child(self.board.clone())
    })
    .child(
        div()
            .text_sm()
            .child(self.board.read(cx).delegate().said()),
    )
```

### `grid_sheet`: A budget on a sheet of Excel's size (page `grid`)

The first two rows and the first column are frozen, and column H is hidden. Try Excel's keys:
- Move: the arrows, Shift and Ctrl with them (Ctrl+Down goes to row 500,001, then to the last row), Tab and Enter round a selection, Ctrl+Home, Ctrl+End, Page Up and Down, Ctrl+Space, Shift+Space, Ctrl+A.
- Size: drag a header's edge, double-click it to fit; drag or double-click just right of the double line between G and I to open H.
- Edit: type to replace a cell, F2 or a double click to edit it; Enter, Tab and the arrows keep it, Ctrl+Enter fills the selection, Escape lets it go, Alt+Enter breaks the line. The months only take numbers.
- Formulas: after an operator, an arrow or a click points at a cell; the names of functions are offered, and Tab takes one.
- Formula bar and name box: click the bar to edit there; type B3, B3:D7 or 预算 into the box to go there.
- Copy and fill: Ctrl+C, Ctrl+X and Ctrl+V, as Excel's text; drag the square at the selection's corner to fill (here it repeats what is selected; an app fills by its own rules), back inside to clear, or double-click it to fill down as far as the column beside goes.
- Filters: the header row has filter buttons (超支's filter is on, and the numbers of the rows it keeps show in the accent): click one, or press Alt+Down on its cell.
- Also: Ctrl+wheel zooms, Shift+F10 asks for the menu.

State: `ledger: Entity<neo_ui::grid::DataGrid<Ledger>>`, `ledger_bar_expanded: bool`.

```rust
v_flex()
    .w_full()
    .gap_2()
    .child({
        // The formula bar shares the grid's editing: one field, here or
        // over the cell.
        let edit = self.ledger.read(cx).edit();
        let (go_to, insert) = (self.ledger.clone(), self.ledger.clone());
        let gallery = cx.entity();
        neo_ui::grid::FormulaBar::new("ledger-bar", &edit)
            .names(Ledger::names())
            .on_go_to(move |name, _, cx| go_to.update(cx, |grid, cx| Ledger::go_to(grid, name, cx)))
            .on_insert_function(move |window, cx| {
                insert.update(cx, |grid, cx| grid.begin_edit(Some("=SUM(".into()), window, cx));
            })
            .expanded(self.ledger_bar_expanded)
            .on_expand_change(move |expanded, _, cx| {
                gallery.update(cx, |this, cx| {
                    this.ledger_bar_expanded = expanded;
                    cx.notify();
                })
            })
    })
    .child(div().w_full().h(rems(28.)).child(self.ledger.clone()))
    .child({
        let grid = self.ledger.read(cx);
        let picked = grid.selection();
        let mode = grid.edit().read(cx).mode();
        h_flex()
            .gap_4()
            .text_sm()
            .child(edit_mode(mode))
            .child(format!("选中 {}", neo_ui::grid::a1_range(picked.bounds())))
            .child(format!("活动单元格 {}", neo_ui::grid::a1_cell(picked.active())))
            .child(format!("缩放 {:.0}%", grid.zoom() * 100.))
            .child(grid.delegate().said.clone())
    })
```

## `crates/gallery/src/pages/input.rs`

```rust
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::{Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_ui::{Button, Checkbox, Choice, CopyButton, DropdownMenu as _, MenuItem, Segmented, Slider, Switch, ZoomControl};
use neo_ui::{ColourMenu, ColourSource, ColourSwatches, Popover, theme_shades};
```

### `button_caret_copy`: Opens a menu, copies (page `button`)

.caret() adds the arrow that says a button opens a menu or a popover. CopyButton copies what it is given and shows Copied for a moment.

```rust
h_flex()
    .items_center()
    .gap_2()
    // The arrow says it opens a menu. Small, as a copy button is, so that
    // the row keeps one height.
    .child(
        Button::new("new-menu")
            .outline()
            .small()
            .icon(IconName::Plus)
            .label("新建")
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item(MenuItem::new("文档"))
                    .item(MenuItem::new("表格"))
                    .item(MenuItem::new("演示文稿"))
            }),
    )
    // It copies, then says so for a moment.
    .child(CopyButton::new("copy-invite", "NEO-UI-2026").tooltip("复制邀请码"))
    .child(
        CopyButton::new("copy-version", "neo-ui Gallery 0.1.1")
            .outline()
            .label("复制版本信息"),
    )
```

### `button_click`: Handling a click (page `button`)

cx.listener hands the view to the handler, to change its state and redraw.

State: `clicks: usize`.

```rust
h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("count")
            .primary()
            .label("点我")
            .on_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            })),
    )
    .child(format!("点了 {} 次", self.clicks))
```

### `button_icons`: With icons (page `button`)

A button with only an icon needs a tooltip that says what it does.

```rust
h_flex()
    .gap_2()
    .child(Button::new("download").primary().icon(IconName::Download).label("下载"))
    .child(Button::new("refresh").outline().icon(IconName::RefreshCw).label("刷新"))
    .child(Button::new("settings").ghost().icon(IconName::Settings).tooltip("设置"))
    .child(Button::new("trash").ghost().icon(IconName::Trash).tooltip("删除"))
```

### `button_sizes`: Sizes (page `button`)

Small in toolbars and dense rows; large for the one action a page is about.

```rust
h_flex()
    .items_center()
    .gap_2()
    .child(Button::new("xs").outline().xsmall().label("特小"))
    .child(Button::new("sm").outline().small().label("小"))
    .child(Button::new("md").outline().label("默认"))
    .child(Button::new("lg").outline().large().label("大"))
```

### `button_states`: States (page `button`)

Loading keeps the button's width, so nothing beside it moves.

```rust
h_flex()
    .gap_2()
    .child(Button::new("off").primary().label("不可用").disabled(true))
    .child(Button::new("busy").outline().label("提交中").loading(true))
    .child(Button::new("on").outline().label("已选中").selected(true))
```

### `button_variants`: Variants (page `button`)

Danger is for what removes something; filled danger for what cannot be undone.

```rust
h_flex()
    .flex_wrap()
    .gap_2()
    .child(Button::new("primary").primary().label("保存"))
    .child(Button::new("secondary").secondary().label("稍后"))
    .child(Button::new("outline").outline().label("导出"))
    .child(Button::new("ghost").ghost().label("取消"))
    .child(Button::new("danger").danger().label("移除"))
    .child(Button::new("danger-filled").danger_filled().label("删除"))
```

### `checkbox_all`: Select all (page `toggles`)

When only some are checked, the parent shows as indeterminate.

State: `chores: [bool; 3]`.

```rust
{
    let done = self.chores.iter().filter(|done| **done).count();
    let all = done == self.chores.len();
    v_flex()
        .gap_2()
        .child(
            Checkbox::new("all")
                .label("全部完成")
                .checked(all)
                .indeterminate(done > 0 && !all)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.chores = [!all; 3];
                    cx.notify();
                })),
        )
        .children(["洗碗", "倒垃圾", "浇花"].into_iter().enumerate().map(
            |(ix, chore)| {
                Checkbox::new(chore)
                    .ml_6()
                    .label(chore)
                    .checked(self.chores[ix])
                    .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                        this.chores[ix] = *checked;
                        cx.notify();
                    }))
            },
        ))
}
```

### `checkbox_basic`: Checkbox (page `toggles`)

The label is part of the control; clicking it checks the box.

State: `agree: bool`.

```rust
v_flex()
    .gap_3()
    .child(
        Checkbox::new("agree")
            .label("我已阅读并同意")
            .checked(self.agree)
            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                this.agree = *checked;
                cx.notify();
            })),
    )
    .child(Checkbox::new("locked").label("不能更改").checked(true).disabled(true))
```

### `colour_alpha`: With opacity (page `colour`)

with_alpha adds a strip over a chequered ground and a field in per cent; the hex field takes eight digits (RRGGBBAA). The plane and the strips move with the arrow keys too.

State: `see_through: Entity<ColourPicker>`, `see_through_alpha: f32`.

```rust
h_flex()
    .items_start()
    .gap_6()
    .child(div().w(rems(18.)).child(self.see_through.clone()))
    .child(
        v_flex()
            .gap_2()
            .child(
                div().size_12().rounded_full().bg(neo_look::picked(
                    self.see_through.read(cx).colour(),
                )
                .opacity(self.see_through_alpha)),
            )
            .child(format!("{:.0}%", self.see_through_alpha * 100.)),
    )
```

### `colour_menu`: Color menu (page `colour`)

What an Office color button drops, in a popover the owner keeps open or closes. The latest colors come first under Recent colors. A pick says where it came from, so the standard orange and the theme's Accent 4, both FFC000, stay apart and only the one picked is marked.

State: `fill_open: bool`, `fill_recent: Vec<Hex>`, `fill: Option<Hex>`, `fill_from: Option<ColourSource>`.

```rust
h_flex()
    .items_center()
    .gap_4()
    .child(
        Popover::new("fill-colour")
            .open(self.fill_open)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.fill_open = *open;
                cx.notify();
            }))
            .trigger(
                Button::new("fill-colour-button")
                    .outline()
                    .small()
                    .icon(IconName::Palette)
                    .label("填充颜色")
                    .caret(),
            )
            .p_2()
            .child(
                ColourMenu::new("fill-colour-menu")
                    .theme(theme_shades(&neo_look::theme_colours()))
                    .standard(neo_look::standard_colours())
                    .recent(self.fill_recent.clone())
                    .none("无填充")
                    .more("更多颜色…")
                    .selected(self.fill)
                    .selected_from(self.fill_from)
                    .on_pick({
                        let view = cx.weak_entity();
                        move |pick, _, cx| {
                            view.update(cx, |this, cx| {
                                this.fill = pick.colour;
                                // Where it was picked, so that only that
                                // swatch is marked: a recent one or one from
                                // the picker is the latest used now.
                                this.fill_from = Some(match pick.from {
                                    ColourSource::Recent(_) | ColourSource::More => {
                                        ColourSource::Recent(0)
                                    }
                                    from => from,
                                });
                                if let Some(colour) = pick.colour {
                                    ColourMenu::remember(&mut this.fill_recent, colour);
                                }
                                this.fill_open = false;
                                cx.notify();
                            })
                            .ok();
                        }
                    }),
            ),
    )
    .child(
        div()
            .size_8()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(cx.theme().border)
            .map(|this| match self.fill {
                Some(fill) => this.bg(neo_look::picked(fill)),
                // No fill: the mark the menu's "No fill" row shows.
                None => this.child(
                    Icon::new(IconName::Ban)
                        .size_4()
                        .text_color(cx.theme().muted_foreground),
                ),
            }),
    )
```

### `colour_picker`: Color picker (page `colour`)

The picker is a view of its own; it emits ColourPicked when the color changes.

State: `picker: Entity<ColourPicker>`, `picked: Hex`.

```rust
h_flex()
    .items_start()
    .gap_6()
    .child(self.picker.clone())
    .child(
        v_flex()
            .gap_2()
            .child(div().size_12().rounded_full().bg(neo_look::picked(self.picked)))
            .child(self.picked.text()),
    )
```

### `colour_swatches`: Swatches (page `colour`)

A grid of ready colors, one stop for Tab; the arrow keys move in two directions and Enter picks.

State: `swatch: Option<Hex>`.

```rust
h_flex()
    .items_center()
    .gap_6()
    .child(
        ColourSwatches::new("tab-colours", neo_look::standard_colours(), 5)
            .accessibility_label("标签颜色")
            .selected(self.swatch)
            .on_pick({
                let view = cx.weak_entity();
                move |colour, _, cx| {
                    view.update(cx, |this, cx| {
                        this.swatch = Some(colour);
                        cx.notify();
                    })
                    .ok();
                }
            }),
    )
    .child(self.swatch.map(|colour| colour.text().to_uppercase()).unwrap_or_default())
```

### `segmented_basic`: Text choices (page `segmented`)

In a trough, the thumb slides to the chosen segment.

State: `view: usize`.

```rust
Segmented::new("view")
    .trough()
    .child("列表")
    .child("网格")
    .child("看板")
    .selected_index(self.view)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.view = *ix;
        cx.notify();
    }))
```

### `segmented_described`: Notes on hover (page `segmented`)

Each choice can carry a note, shown while the pointer rests on it and read by a screen reader after its name, such as the path an interpreter version stands for.

State: `interpreter: usize`.

```rust
Segmented::new("interpreter")
    .joined()
    .child("Python 3.11")
    .description("/usr/bin/python3.11")
    .child("Python 3.12")
    .description("/usr/bin/python3.12")
    .child("自动")
    .description("用项目要求的版本")
    .selected_index(self.interpreter)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.interpreter = *ix;
        cx.notify();
    }))
```

### `segmented_kinds`: Kinds (page `segmented`)

Small, separate buttons (the default, whose color fades over), joined, and disabled.

State: `density: usize`.

```rust
{
    let choices = |segmented: Segmented| {
        segmented
            .child("紧凑")
            .child("标准")
            .child("宽松")
            .selected_index(self.density)
    };
    v_flex()
        .items_start()
        .gap_3()
        .child(choices(Segmented::new("small").small()))
        .child(choices(Segmented::new("plain")))
        .child(choices(Segmented::new("joined").joined()))
        .child(choices(Segmented::new("off").disabled(true)))
}
```

### `segmented_marks`: With icons (page `segmented`)

An icon in front of each label, for choices people recognize by sight.

State: `align: usize`.

```rust
Segmented::new("layout")
    .child_with(Icon::new(IconName::List).xsmall(), "列表")
    .child_with(Icon::new(IconName::LayoutGrid).xsmall(), "网格")
    .child_with(Icon::new(IconName::Columns2).xsmall(), "分栏")
    .selected_index(self.align)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.align = *ix;
        cx.notify();
    }))
```

### `segmented_rule`: Which one to use (page `segmented`)

Joined: one short value out of two to five short options, such as light or dark. In a trough: only to switch what is shown below it. Separate buttons that wrap: many options, or ones that may not fit one row, such as colors.

State: `pick_mode: usize`, `pick_pane: usize`, `pick_color: usize`.

```rust
{
    let muted = cx.theme().muted_foreground;
    let caption = move |text: &'static str| {
        div()
            .text_size(neo_look::CAPTION)
            .text_color(muted)
            .child(text)
    };
    let colors = [
        ("青", 0x14b8a6),
        ("绿", 0x16a34a),
        ("蓝", 0x2563eb),
        ("紫", 0x7c3aed),
        ("橙", 0xea580c),
        ("红", 0xdc2626),
        ("粉", 0xdb2777),
        ("灰", 0x71717a),
    ];
    h_flex()
        .flex_wrap()
        .items_start()
        .gap_8()
        .child(
            v_flex()
                .gap_2()
                .child(caption("一个短值：两到五个短选项"))
                .child(
                    Segmented::new("pick-mode")
                        .joined()
                        .child("浅色")
                        .child("深色")
                        .child("跟随系统")
                        .selected_index(self.pick_mode)
                        .on_click(cx.listener(|this, ix: &usize, _, cx| {
                            this.pick_mode = *ix;
                            cx.notify();
                        })),
                ),
        )
        .child(
            v_flex()
                .gap_2()
                .child(caption("切换下面显示的内容"))
                .child(
                    Segmented::new("pick-pane")
                        .trough()
                        .child("文件")
                        .child("日志")
                        .child("输出")
                        .selected_index(self.pick_pane)
                        .on_click(cx.listener(|this, ix: &usize, _, cx| {
                            this.pick_pane = *ix;
                            cx.notify();
                        })),
                ),
        )
        .child(
            v_flex()
                .gap_2()
                .max_w(rems(18.))
                .child(caption("选项很多，或一行放不下"))
                .child(h_flex().flex_wrap().gap(rems(0.375)).children(
                    colors.into_iter().enumerate().map(|(place, (name, hex))| {
                        Choice::new(("pick-color", place), name)
                            .dot(div().size_2().rounded_full().bg(rgb(hex)))
                            .chosen(place == self.pick_color)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.pick_color = place;
                                cx.notify();
                            }))
                    }),
                )),
        )
}
```

### `slider_basic`: Continuous (page `slider`)

Subscribe to the state's SliderEvent to follow the value.

State: `volume: f32`.

```rust
v_flex()
    .w(rems(18.))
    .gap_2()
    .child(
        Slider::new("volume", self.volume)
            .accessibility_label("音量")
            .on_change(cx.listener(|this, volume: &f32, _, cx| {
                this.volume = *volume;
                cx.notify();
            })),
    )
    .child(format!("音量 {:.0}", self.volume))
```

### `slider_steps`: In steps (page `slider`)

The state's step snaps the thumb; here every quarter.

State: `brightness: f32`.

```rust
v_flex()
    .w(rems(18.))
    .gap_2()
    .child(
        Slider::new("brightness", self.brightness)
            .step(25.)
            .accessibility_label("亮度")
            .on_change(cx.listener(|this, brightness: &f32, _, cx| {
                this.brightness = *brightness;
                cx.notify();
            })),
    )
```

### `switch_basic`: Switch (page `toggles`)

The handler gets what the switch would become.

State: `wifi: bool`, `airplane: bool`.

```rust
v_flex()
    .gap_3()
    .child(
        Switch::new("wifi")
            .label("无线网络")
            .checked(self.wifi)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.wifi = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("airplane")
            .label("飞行模式")
            .checked(self.airplane)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.airplane = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("managed")
            .label("由管理员设置")
            .checked(true)
            .disabled(true),
    )
```

### `switch_rows`: Switches in a list (page `toggles`)

A row that is turned off fades, but its switch still works, so it keeps its strength; off, a switch is light enough not to be the loudest thing in the row.

State: `plugins: [bool; 2]`.

```rust
v_flex()
    .w_full()
    .children(
        [
            ("spelling", "拼写检查", "边写边标出拼错的词", "2.4.0"),
            ("legacy-import", "旧版导入", "打开 2019 年以前的文件", "1.0.3"),
        ]
        .into_iter()
        .enumerate()
        .map(|(place, (id, name, note, version))| {
            let on = self.plugins[place];
            let quiet = cx.theme().muted_foreground;
            h_flex()
                .w_full()
                .gap_3()
                .py_2()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(
                    Switch::new(id)
                        .accessibility_label(name)
                        .checked(on)
                        .on_click(cx.listener(move |this, on: &bool, _, cx| {
                            this.plugins[place] = *on;
                            cx.notify();
                        })),
                )
                // A row that is turned off fades; its switch still works.
                .child(
                    h_flex()
                        .flex_1()
                        .gap_3()
                        .when(!on, |faded| faded.opacity(0.5))
                        .child(
                            v_flex().flex_1().child(name).child(
                                div()
                                    .text_size(neo_look::CAPTION)
                                    .text_color(quiet)
                                    .child(note),
                            ),
                        )
                        .child(
                            div()
                                .text_size(neo_look::CAPTION)
                                .text_color(quiet)
                                .child(version),
                        ),
                )
        }),
    )
```

### `zoom_document`: A document's zoom (page `zoom`)

As in Word's status bar. The level drops the presets and the fits; a drag near the middle lands on 100%.

State: `zoom: f32`.

```rust
v_flex()
    .gap_2()
    .child(
        ZoomControl::new("zoom-document", self.zoom)
            .presets([50., 75., 100., 150., 200.])
            .fit("page-width", "页宽")
            .fit("whole-page", "整页")
            .on_change(cx.listener(|this, percent: &f32, _, cx| {
                this.zoom = *percent;
                cx.notify();
            }))
            .on_fit(cx.listener(|this, fit: &SharedString, _, cx| {
                this.zoom = if fit.as_ref() == "page-width" { 140. } else { 80. };
                cx.notify();
            })),
    )
    .child(format!("文档显示为 {:.0}%", self.zoom))
```

### `zoom_slides`: With a fit button (page `zoom`)

As in PowerPoint, from 10% to 400%. The slider gives way when the window is narrow.

State: `slide_zoom: f32`, `slide_zoom_slider: bool`.

```rust
h_flex()
    .gap_4()
    .items_center()
    .child(
        ZoomControl::new("zoom-slides", self.slide_zoom)
            .range(10., 400.)
            .slider_shown(self.slide_zoom_slider)
            .fit_button("fit-slide", "使幻灯片适应当前窗口")
            .on_change(cx.listener(|this, percent: &f32, _, cx| {
                this.slide_zoom = *percent;
                cx.notify();
            }))
            .on_fit(cx.listener(|this, _: &SharedString, _, cx| {
                this.slide_zoom = 66.;
                cx.notify();
            })),
    )
    .child(
        Switch::new("zoom-slider-shown")
            .label("显示滑块")
            .checked(self.slide_zoom_slider)
            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                this.slide_zoom_slider = *checked;
                cx.notify();
            })),
    )
```

## `crates/gallery/src/pages/layout.rs`

```rust
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, CONTROL, radius_lg};
use neo_ui::settings::SettingRow;
use neo_ui::split::Split;
use neo_ui::{Button, Checkbox, CollapsibleSection, HoverRow, Input, RowSurface, Segmented, Switch, field, field_set, fields, floating, inset, separator};
```

### `collapse_section`: Collapsible section (page `containers`)

The view keeps whether it is open; the section animates the height.

State: `advanced_open: bool`.

```rust
CollapsibleSection::new("advanced", self.advanced_open)
    .accessibility_label("高级选项")
    .w_full()
    .header(
        Button::new("advanced-toggle")
            .ghost()
            .small()
            .icon(if self.advanced_open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .label("高级选项")
            .accessibility_expanded(self.advanced_open)
            .on_click(cx.listener(|this, _, _, cx| {
                this.advanced_open = !this.advanced_open;
                cx.notify();
            })),
    )
    .content(
        v_flex()
            .gap_2()
            .pt_2()
            .pl_6()
            .child(Checkbox::new("verbose").label("记录详细日志"))
            .child(Checkbox::new("experimental").label("启用实验功能")),
    )
```

### `field_basic`: Field (page `form`)

A label over the control and a description under it.

State: `name: Entity<InputState>`.

```rust
field()
    .label("显示名称")
    .description("别人看到的名字，随时可以改。")
    .control(Input::new(&self.name))
    .w(rems(24.))
```

### `field_horizontal`: Side by side (page `form`)

The label on the left and the control on the right, for switches.

State: `wifi: bool`.

```rust
v_flex().w(rems(26.)).child(
    field()
        .horizontal()
        .label("无线网络")
        .description("连接附近的网络")
        .control(
            Switch::new("wifi-field")
                .checked(self.wifi)
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.wifi = *on;
                    cx.notify();
                })),
        ),
)
```

### `field_set`: Field set (page `form`)

Fields that belong together, under one heading.

State: `site: Entity<InputState>`, `password: Entity<InputState>`.

```rust
field_set("连接")
    .child(
        fields()
            .child(field().label("地址").control(Input::new(&self.site)))
            .child(field().label("密码").control(Input::new(&self.password))),
    )
```

### `hover_rows`: Hover rows (page `containers`)

An app's own list, tree or rail: the row's fill eases in under the pointer, the chosen one keeps it, and Tab rings it. The row can show more while the pointer is over it.

State: `recent: usize`.

```rust
v_flex()
    .w_full()
    .gap_px()
    .children(
        ["周报.knd", "预算.kns", "发布会.knp"]
            .into_iter()
            .enumerate()
            .map(|(ix, name)| {
                let row = HoverRow::new(("recent-file", ix), window, cx)
                    .surface(RowSurface::Page)
                    .selected(self.recent == ix)
                    .focusable()
                    .aria_label(name)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.recent = ix;
                        cx.notify();
                    }));
                // When it was changed shows while the pointer is over the row.
                let hover = row.hover_state();
                row.h(CONTROL)
                    .px_3()
                    .gap_2()
                    .child(Icon::new(IconName::FileText).size_4())
                    .child(div().flex_1().min_w_0().truncate().child(name))
                    .when(hover.hovered, |row| {
                        row.child(
                            div()
                                .text_size(CAPTION)
                                .opacity(hover.progress)
                                .child("昨天修改"),
                        )
                    })
            }),
    )
```

### `setting_rows`: Setting rows (page `form`)

The rows of a settings page; stacked puts the control under the name.

State: `wifi: bool`, `density: usize`.

```rust
v_flex()
    .w_full()
    .gap_4()
    .child(
        SettingRow::new("自动检查更新")
            .note("有新版本时在后台下载，下次启动时安装。")
            .control(
                Switch::new("auto-update")
                    .accessibility_label("自动检查更新")
                    .checked(self.wifi)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.wifi = *on;
                        cx.notify();
                    })),
            )
            .wide(true),
    )
    .child(
        SettingRow::new("界面密度")
            .note("列表和表格的行距。")
            .control(
                Segmented::new("row-density")
                    .child("紧凑")
                    .child("标准")
                    .child("宽松")
                    .selected_index(self.density)
                    .on_click(cx.listener(|this, ix: &usize, _, cx| {
                        this.density = *ix;
                        cx.notify();
                    })),
            )
            .stacked(),
    )
```

### `split_workspace`: A presentation's window (page `split`)

The outline, the slide over its notes, and the properties. Drag a divider; past half a pane's least size the outline, the notes and the properties snap shut, and a double click on the divider opens them again. Tab reaches each divider: the arrow keys move it (with Shift, further), Home and End take its pane to its least and most size, Enter collapses or opens it. A wider window widens the slide alone.

State: `workspace: Entity<SplitState>`, `editor_notes: Entity<SplitState>`.

```rust
{
    let muted = cx.theme().muted_foreground;
    let pane = |title: &'static str, note: &'static str| {
        v_flex()
            .size_full()
            .p_3()
            .gap_1()
            .child(div().font_weight(FontWeight::MEDIUM).child(title))
            .child(div().text_size(CAPTION).text_color(muted).child(note))
    };
    let (outline, notes) = (
        self.workspace.read(cx).open_size(0).unwrap_or_default(),
        self.editor_notes.read(cx).open_size(1).unwrap_or_default(),
    );
    v_flex()
        .w_full()
        .gap_2()
        .child(
            div()
                .w_full()
                .h(rems(24.))
                .rounded(radius_lg(cx))
                .border_1()
                .border_color(cx.theme().border)
                .overflow_hidden()
                .child(
                    Split::new("workspace", &self.workspace)
                        .named_pane(
                            "大纲",
                            pane("大纲", "拖动右边的分隔条；拖得比最窄还窄一半就收起，双击分隔条再打开。"),
                        )
                        .named_pane(
                            "编辑区",
                            Split::new("editor-notes", &self.editor_notes)
                                .named_pane(
                                    "幻灯片",
                                    pane("幻灯片", "窗口变宽时变宽的是这里，两边的窗格宽度不变。"),
                                )
                                .named_pane(
                                    "备注",
                                    pane("备注", "上下拖动分隔条，或者按 Tab 到它上面，用上下方向键移动。"),
                                ),
                        )
                        .named_pane(
                            "属性",
                            pane("属性", "Home 和 End 让它最窄或最宽，Enter 收起或打开，加 Shift 一次移动更多。"),
                        ),
                ),
        )
        .child(
            div()
                .text_size(CAPTION)
                .text_color(muted)
                .child(format!("大纲宽 {outline}，备注高 {notes}")),
        )
}
```

### `surfaces`: Surfaces (page `containers`)

Inset sinks into the page; floating rises over it.

```rust
v_flex()
    .w_full()
    .gap_4()
    .child(inset(cx).p_4().child("inset：嵌在页面里，放次要内容。"))
    .child(separator(cx))
    .child(floating(cx).p_4().child("floating：浮在内容上面，比如弹出层。"))
```

## `crates/gallery/src/pages/markdown.rs`

```rust
use std::time::Duration;
use gpui_kit::component::v_flex;
use gpui_kit::*;
use neo_ui::markdown::{Markdown, MarkdownState};
use neo_ui::{Button, Toast};
```

### `markdown_static`: Markdown text (page `markdown`)

Each code block has its language and a copy button. A link does only what the app says; images are not loaded.

```rust
// Markdown that is written already: release notes, a message in a history.
Markdown::new(
    "release-notes",
    r#"## 0.3 版本

这一版的重点是**启动更快**，还有几处小改动：

- 冷启动快了一倍
- 表格可以按列排序
- 修好了暗色下 `Select` 的边框

| 平台 | 状态 |
| --- | --- |
| Windows | 已发布 |
| macOS | 测试中 |

升级前先读一遍[迁移指南](https://neo-ui.dev/upgrade)。

~~~rust
let reply = cx.new(MarkdownState::new);
reply.update(cx, |reply, cx| reply.push("你好", cx));
~~~
"#,
)
// A link does only this: here, say where it would go.
.on_link_click(|url, window, cx| {
    Toast::info(format!("会打开 {url}")).show(window, cx);
})
```

### `markdown_stream`: A reply coming in (page `markdown`)

Push each piece as it comes; it is drawn once a frame, and an unfinished code block already shows as one.

State: `reply: Entity<MarkdownState>`, `replying: bool`.

```rust
// A reply that comes in a few characters at a time: `simulate_reply` pushes
// each piece into `self.reply` as it comes, and finishes it at the end.
v_flex()
    .w_full()
    .items_start()
    .gap_3()
    .child(
        Button::new("simulate-reply")
            .label(if self.replying {
                "正在回复…"
            } else {
                "模拟回复"
            })
            .disabled(self.replying)
            .on_click(cx.listener(|this, _, _, cx| this.simulate_reply(cx))),
    )
    .child(Markdown::stream(&self.reply).w_full())
```

## `crates/gallery/src/pages/motion.rs`

```rust
use std::time::Instant;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{Motion, SLOW, radius_lg};
use neo_ui::{Button, MotionDirection, MotionStage, RevealOrigin, Segmented, transition_color};
```

### `colour_transition`: Color transition (page `motion`)

transition_color eases from the color shown to the new one, also from and to transparent.

State: `warm: bool`.

```rust
{
    let target = if self.warm { cx.theme().danger } else { cx.theme().primary };
    let colour = transition_color("swatch", target, SLOW, window, cx);
    h_flex()
        .items_center()
        .gap_4()
        .child(div().size_12().rounded(radius_lg(cx)).bg(colour))
        .child(
            Button::new("swap-colour")
                .outline()
                .small()
                .label("换个颜色")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.warm = !this.warm;
                    cx.notify();
                })),
        )
}
```

### `motion_levels`: How much moves (page `motion`)

Full moves everything, Reduced only fades, Off changes at once. The system's reduced-motion setting turns Full into Reduced.

```rust
Segmented::new("motion-level")
    .trough()
    .child("完整")
    .child("减少")
    .child("关闭")
    .selected_index(match neo_look::chosen(cx).motion() {
        Motion::Full => 0,
        Motion::Reduced => 1,
        Motion::Off => 2,
    })
    .on_click(|ix: &usize, _, cx| {
        let motion = [Motion::Full, Motion::Reduced, Motion::Off][*ix];
        neo_look::choose(neo_look::chosen(cx).with_motion(motion), cx);
    })
```

### `motion_stage`: Entrance (page `motion`)

MotionStage replays its entrance whenever its key changes; the app uses it for pages and tabs.

State: `card: usize`.

```rust
v_flex()
    .items_start()
    .gap_3()
    .child(
        Button::new("next-card")
            .outline()
            .small()
            .icon(IconName::RefreshCw)
            .label("换一张")
            .on_click(cx.listener(|this, _, _, cx| {
                this.card += 1;
                cx.notify();
            })),
    )
    .child(
        // A new key replays the entrance: a fade and 10px of travel.
        MotionStage::new("card-stage", format!("card-{}", self.card))
            .direction(MotionDirection::Vertical)
            .distance(px(10.))
            .duration(SLOW)
            .child(
                v_flex()
                    .w(rems(16.))
                    .p_4()
                    .gap_1()
                    .rounded(radius_lg(cx))
                    .bg(cx.theme().muted)
                    .child(div().font_semibold().child(format!("第 {} 张", self.card + 1)))
                    .child(div().text_sm().child("换卡片时，新内容从下方淡入。")),
            ),
    )
```

### `sidebar_fold`: Sidebar fold (page `motion`)

SidebarFold eases the width and fades the labels; reversed mid-way, it turns back from where it is.

State: `demo_fold: SidebarFold`, `demo_folded: bool`.

```rust
{
    let fold = self.demo_fold.sync(self.demo_folded, Instant::now(), neo_look::motion(cx));
    if fold.is_animating() {
        window.request_animation_frame();
    }
    h_flex()
        .items_start()
        .gap_4()
        .child(
            v_flex()
                .w(fold.width())
                .p_1()
                .gap_1()
                .overflow_hidden()
                .rounded(radius_lg(cx))
                .bg(cx.theme().sidebar)
                .children([(IconName::House, "首页"), (IconName::Search, "搜索"), (IconName::Settings, "设置")].map(
                    |(icon, label)| {
                        h_flex()
                            .h(rems(2.))
                            .px_2()
                            .gap_2()
                            .child(Icon::new(icon).size(rems(1.)))
                            .child(div().opacity(fold.text_opacity()).child(label))
                    },
                )),
        )
        .child(
            Button::new("fold-demo")
                .outline()
                .small()
                .label(if self.demo_folded { "展开" } else { "收起" })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.demo_folded = !this.demo_folded;
                    cx.notify();
                })),
        )
}
```

### `theme_reveal`: Circular theme reveal (page `motion`)

The new look opens in a circle from the click. The title bar's toggle and the Appearance page do the same.

```rust
Button::new("reveal-here")
    .primary()
    .icon(if cx.theme().is_dark() { IconName::Sun } else { IconName::Moon })
    .label(if cx.theme().is_dark() { "从这里切到浅色" } else { "从这里切到深色" })
    .on_click(cx.listener(|this, click: &ClickEvent, window, cx| {
        this.flip_mode(RevealOrigin::From(click.position()), window, cx);
    }))
```

## `crates/gallery/src/pages/office.rs`

```rust
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_look::Hex;
use neo_ui::{MenuItem, SheetTab, SheetTabs, ThumbnailDelegate, ThumbnailEvent, ThumbnailList};
```

### `sheet_tabs_many`: More sheets than room (page `sheet_tabs`)

The active tab is scrolled into view; the arrows scroll by a tab, the wheel sideways, and the menu lists every sheet.

State: `many_active: u64`.

```rust
div().w(rems(26.)).child(
    SheetTabs::new("many-sheets")
        .tabs((1..=30).map(|key| SheetTab::new(key, format!("第 {key} 周"))))
        .active(self.many_active)
        .on_select({
            let view = cx.weak_entity();
            move |key, _, cx| {
                view.update(cx, |this, cx| {
                    this.many_active = key;
                    cx.notify();
                })
                .ok();
            }
        }),
)
```

### `sheet_tabs_workbook`: A workbook (page `sheet_tabs`)

Double-click or F2 renames, Ctrl+Shift+Left and Right move, Delete deletes, a right click or Shift+F10 opens the tab's menu. A name Excel would refuse stays in the field with why.

State: `sheets: Vec<(u64, SharedString, Option<Hex>)>`, `sheet_active: u64`, `sheet_renaming: Option<u64>`.

```rust
v_flex().w_full().h(rems(5.)).justify_end().child({
    let view = cx.weak_entity();
    let (select, renaming, rename, reorder, delete, add, on_menu) = (
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view.clone(),
        view,
    );
    SheetTabs::new("workbook")
        .tabs(self.sheets.iter().map(|(key, name, colour)| {
            SheetTab::new(*key, name.clone()).colour(colour.map(neo_look::picked))
        }))
        .active(self.sheet_active)
        .renaming(self.sheet_renaming)
        .on_select(move |key, _, cx| {
            select
                .update(cx, |this, cx| {
                    this.sheet_active = key;
                    cx.notify();
                })
                .ok();
        })
        .on_renaming_change(move |key, _, cx| {
            renaming
                .update(cx, |this, cx| {
                    this.sheet_renaming = key;
                    cx.notify();
                })
                .ok();
        })
        .on_rename(move |key, name, _, cx| {
            rename
                .update(cx, |this, cx| {
                    // Excel's rules for a sheet's name.
                    let name = name.trim();
                    if name.is_empty()
                        || name.chars().count() > 31
                        || name.contains([':', '\\', '/', '?', '*', '[', ']'])
                    {
                        return Err("名称不能为空、不能超过 31 个字符，也不能含 : \\ / ? * [ ]".into());
                    }
                    let taken = this.sheets.iter().any(|(other, kept, _)| {
                        *other != key && kept.to_lowercase() == name.to_lowercase()
                    });
                    if taken {
                        return Err("已经有同名的工作表了".into());
                    }
                    if let Some(sheet) = this.sheets.iter_mut().find(|sheet| sheet.0 == key) {
                        sheet.1 = name.to_owned().into();
                    }
                    cx.notify();
                    Ok(())
                })
                .unwrap_or(Ok(()))
        })
        .on_reorder(move |key, before, _, cx| {
            reorder
                .update(cx, |this, cx| {
                    let Some(from) = this.sheets.iter().position(|sheet| sheet.0 == key) else {
                        return;
                    };
                    let sheet = this.sheets.remove(from);
                    let to = before
                        .and_then(|before| this.sheets.iter().position(|kept| kept.0 == before))
                        .unwrap_or(this.sheets.len());
                    this.sheets.insert(to, sheet);
                    cx.notify();
                })
                .ok();
        })
        .on_delete(move |key, _, cx| {
            delete
                .update(cx, |this, cx| {
                    // A workbook keeps one sheet at least.
                    if this.sheets.len() > 1 {
                        this.sheets.retain(|sheet| sheet.0 != key);
                        if this.sheet_active == key {
                            this.sheet_active = this.sheets[0].0;
                        }
                        cx.notify();
                    }
                })
                .ok();
        })
        .on_add(move |_, cx| {
            add.update(cx, |this, cx| {
                this.sheets_made += 1;
                let key = this.sheets_made;
                this.sheets.push((key, format!("Sheet{key}").into(), None));
                this.sheet_active = key;
                cx.notify();
            })
            .ok();
        })
        .context_menu(move |key, menu, _, _| {
            let (rename, colour, clear) = (on_menu.clone(), on_menu.clone(), on_menu.clone());
            menu.item(MenuItem::new("重命名").on_click(move |_, _, cx| {
                rename
                    .update(cx, |this, cx| {
                        this.sheet_renaming = Some(key);
                        cx.notify();
                    })
                    .ok();
            }))
            .separator()
            .item(MenuItem::new("标签颜色：绿色").on_click(move |_, _, cx| {
                colour
                    .update(cx, |this, cx| {
                        if let Some(sheet) = this.sheets.iter_mut().find(|sheet| sheet.0 == key) {
                            sheet.2 = Some(neo_look::standard_colours()[5]);
                        }
                        cx.notify();
                    })
                    .ok();
            }))
            .item(MenuItem::new("无颜色").on_click(move |_, _, cx| {
                clear
                    .update(cx, |this, cx| {
                        if let Some(sheet) = this.sheets.iter_mut().find(|sheet| sheet.0 == key) {
                            sheet.2 = None;
                        }
                        cx.notify();
                    })
                    .ok();
            }))
        })
})
```

### `thumbnails_slides`: A presentation's slides (page `thumbnails`)

Up and Down move, Shift chooses a run, Ctrl+Up and Ctrl+Down move the chosen slides, Enter adds one after the current one, Delete deletes; drag one or several to another place. The third slide is hidden, so drawn dimmed.

State: `deck: Entity<ThumbnailList<Deck>>`.

```rust
h_flex()
    .items_start()
    .gap_4()
    .child(div().w(rems(13.)).h(rems(26.)).child(self.deck.clone()))
    .child({
        let deck = self.deck.read(cx);
        let (chosen, current) = deck.selection();
        v_flex()
            .gap_1()
            .child(format!("选中 {} 张", chosen.len()))
            .children(current.map(|key| format!("当前：第 {key} 号幻灯片")))
    })
```

### `thumbnails_strip`: Along a strip (page `thumbnails`)

The same list running across, as a viewer's strip of pages; Left and Right move along it.

State: `strip: Entity<ThumbnailList<Deck>>`.

```rust
div().w_full().h(rems(7.5)).child(self.strip.clone())
```

## `crates/gallery/src/pages/overlay.rs`

```rust
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Side, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{CAPTION, radius_lg};
use neo_ui::{Button, ContextMenuExt as _, DropdownMenu as _, Input, Menu, MenuItem, PointMenu, Popover, Switch, Tooltip, menu_picker, more_button, tooltip};
```

### `menu_at_point`: Menu at a point (page `menu`)

Opens where its owner says, such as at the text cursor on Shift+F10; here, where the right click landed. The owner keeps it while it is open.

State: `point_said: SharedString`, `point_menu: Option<PointMenu>`.

```rust
{
    let said = self.point_said.clone();
    div()
        .id("point-area")
        .h(rems(6.))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(cx.theme().border)
        .text_color(cx.theme().muted_foreground)
        .child(format!("在这里点右键，菜单开在按下的那一点：{said}"))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                let view = cx.weak_entity();
                let did = move |what: &'static str| {
                    let view = view.clone();
                    move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                        view.update(cx, |this, cx| {
                            this.point_said = what.into();
                            cx.notify();
                        })
                        .ok();
                    }
                };
                this.point_menu = Some(PointMenu::open(
                    event.position,
                    window,
                    cx,
                    move |menu, _, _| {
                        menu.item(MenuItem::new("剪切").on_click(did("剪切")))
                            .item(MenuItem::new("复制").on_click(did("复制")))
                            .item(MenuItem::new("粘贴").on_click(did("粘贴")))
                    },
                    |this, _, cx| {
                        this.point_menu = None;
                        cx.notify();
                    },
                ));
                cx.notify();
            }),
        )
        .children(self.point_menu.as_ref().map(PointMenu::render))
}
```

### `menu_context`: Right-click menu (page `menu`)

Opens where the pointer is, or with Shift+F10. Headings and checks for choosing one, a submenu for the rest.

State: `menu_sort: usize`.

```rust
{
    let view = cx.weak_entity();
    let sort = self.menu_sort;
    let orders = ["名称", "修改日期", "大小"];
    div()
        .id("files-area")
        .h(rems(6.))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(cx.theme().border)
        .text_color(cx.theme().muted_foreground)
        .child(format!("在这里点右键：按{}排列", orders[sort]))
        .context_menu(move |menu, _, _| {
            let order = |place: usize| {
                let view = view.clone();
                MenuItem::new(orders[place])
                    .checked(place == sort)
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.menu_sort = place;
                            cx.notify();
                        })
                        .ok();
                    })
            };
            menu.label("排列方式")
                .item(order(0))
                .item(order(1))
                .item(order(2))
                .separator()
                .submenu("新建", |menu, _, _| menu.item("文件夹").item("文本文档"))
                .item(MenuItem::new("刷新").icon(IconName::RefreshCw))
        })
}
```

### `menu_dropdown`: More (page `menu`)

The quiet "…" button at the end of a row. A command runs once the menu has closed; a hint goes after its label, a description under it.

State: `menu_said: SharedString`.

```rust
{
    let view = cx.weak_entity();
    let did = move |what: &'static str| {
        let view = view.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.menu_said = what.into();
                cx.notify();
            })
            .ok();
        }
    };
    let menu = move |menu: Menu, _: &mut Window, _: &mut App| {
        menu.accessibility_label("季度报告.docx")
            .item(
                MenuItem::new("打开")
                    .icon(IconName::FolderOpen)
                    .hint("双击")
                    .on_click(did("打开")),
            )
            .item(
                MenuItem::new("导出")
                    .icon(IconName::Download)
                    .description("存成 PDF 或纯文本")
                    .on_click(did("导出")),
            )
            .item(MenuItem::new("共享").icon(IconName::Share2).disabled(true))
            .separator()
            .item(
                MenuItem::new("删除")
                    .icon(IconName::Trash)
                    .danger()
                    .on_click(did("删除")),
            )
    };
    h_flex()
        .items_center()
        .gap_3()
        .child("季度报告.docx")
        .child(
            more_button("report-more")
                .small()
                .dropdown_menu_with_anchor(Anchor::TopRight, menu),
        )
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child(format!("上次选的：{}", self.menu_said)),
        )
}
```

### `menu_picker`: Picker (page `menu`)

Shows what is picked out of a few; the menu checks it on the right.

State: `menu_view: usize`.

```rust
{
    let view = cx.weak_entity();
    let picked = self.menu_view;
    let layouts = ["列表", "网格", "卡片"];
    menu_picker("layout-picker", layouts[picked], cx)
        .w(rems(12.))
        .dropdown_menu(move |menu, _, _| {
            let menu = menu.check_side(Side::Right).min_w(rems(12.));
            layouts.into_iter().enumerate().fold(menu, |menu, (place, layout)| {
                let view = view.clone();
                menu.item(MenuItem::new(layout).checked(place == picked).on_click(
                    move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.menu_view = place;
                            cx.notify();
                        })
                        .ok();
                    },
                ))
            })
        })
}
```

### `popover_basic`: Popover (page `popover`)

Settings that apply at once, under a title that also names the panel for a screen reader.

State: `popover_hidden: bool`, `popover_sizes: bool`.

```rust
h_flex().child(
    Popover::new("view-options")
        .title("显示")
        .trigger(
            Button::new("view-options-trigger")
                .outline()
                .small()
                .icon(IconName::SlidersHorizontal)
                .label("显示"),
        )
        .child(
            v_flex()
                .w(rems(14.))
                .gap_3()
                .child(
                    Switch::new("show-hidden")
                        .label("显示隐藏的文件")
                        .checked(self.popover_hidden)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.popover_hidden = *on;
                            cx.notify();
                        })),
                )
                .child(
                    Switch::new("show-sizes")
                        .label("显示文件大小")
                        .checked(self.popover_sizes)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.popover_sizes = *on;
                            cx.notify();
                        })),
                ),
        ),
)
```

### `popover_controlled`: Kept open by its owner (page `popover`)

The view keeps whether it is open, so its own buttons can close it.

State: `popover_open: bool`, `name: Entity<InputState>`.

```rust
h_flex().child(
    Popover::new("rename-popover")
        .anchor(Anchor::TopRight)
        .title("重命名")
        .open(self.popover_open)
        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
            this.popover_open = *open;
            cx.notify();
        }))
        .trigger(
            Button::new("rename-trigger")
                .outline()
                .small()
                .icon(IconName::Pencil)
                .label("重命名"),
        )
        .child(
            v_flex()
                .w(rems(16.))
                .gap_3()
                .child(Input::new(&self.name))
                .child(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("rename-cancel")
                                .ghost()
                                .small()
                                .label("取消")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.popover_open = false;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("rename-save")
                                .primary()
                                .small()
                                .label("保存")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.popover_open = false;
                                    cx.notify();
                                })),
                        ),
                ),
        ),
)
```

### `tooltip_basic`: Tooltip (page `tooltip`)

For an icon alone, or for text cut short. It fades in after a short rest.

```rust
h_flex()
    .items_center()
    .gap_6()
    .child(
        Button::new("tip-bold")
            .ghost()
            .icon(IconName::Bold)
            .tooltip("加粗"),
    )
    .child(
        div()
            .id("tip-long-name")
            .w(rems(10.))
            .truncate()
            .child("二〇二六年第四季度工作总结（定稿）.docx")
            .tooltip(tooltip("二〇二六年第四季度工作总结（定稿）.docx")),
    )
```

### `tooltip_rich`: Richer (page `tooltip`)

A few lines drawn of its own; give it the words a screen reader should read.

```rust
div()
    .id("node-status")
    .flex()
    .items_center()
    .gap_2()
    .child(
        div()
            .size(rems(0.5))
            .rounded(rems(0.25))
            .bg(cx.theme().success),
    )
    .child("节点在线")
    .tooltip(|window, cx| {
        Tooltip::element(|_, cx| {
            v_flex()
                .py_1()
                .gap_0p5()
                .child(div().font_weight(FontWeight::MEDIUM).child("3 / 20 人在线"))
                .child(
                    div()
                        .text_size(CAPTION)
                        .text_color(cx.theme().muted_foreground)
                        .child("延迟 32 毫秒，已运行 6 小时"),
                )
        })
        .accessibility_label("3 / 20 人在线，延迟 32 毫秒，已运行 6 小时")
        .build(window, cx)
    })
```

### `tooltip_shortcut`: With keys (page `tooltip`)

The keys after the text, shown the Mac's way on a Mac. Also says why a control is off.

```rust
div()
    .id("publish-wrap")
    .flex()
    .tooltip(|window, cx| {
        Tooltip::new("先保存才能发布")
            .shortcut("Ctrl+S")
            .build(window, cx)
    })
    .child(
        Button::new("publish")
            .primary()
            .label("发布")
            .disabled(true),
    )
```

## `crates/gallery/src/pages/prompt.rs`

```rust
use std::time::Duration;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_ui::chat::{AttachmentStatus, ChatAvatar, ChatMessage, ChatRole, PromptAttachment, PromptInput, PromptInputEvent, PromptInputState, PromptSuggestion, PromptTrigger, RefusalReason, SuggestionQuery};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, DropdownMenu as _, MenuItem, Tag, Toast};
```

### `prompt_attachments`: Attachments as they go up (page `prompt`)

Each chip shows its name, its size and how its upload is getting on; one that failed can be tried again. Nothing is sent until every one is ready.

State: `prompt_demo: pages::prompt::PromptDemo`.

```rust
// What the app says about each attachment: going up (with how far, when it
// knows), failed (with why, and a button to try again), or ready. Nothing is
// sent while one is going up or has failed. Backspace in the empty box takes
// the last one away.
PromptInput::new(&self.prompt_demo.chips).attach_button(true)
```

### `prompt_context`: What goes with the prompt (page `prompt`)

A row at the top of the box holds the app's own choice, here how much of the document to send, from a menu. It is in sight before anything is sent, and Tab meets it before the words.

State: `prompt_demo: pages::prompt::PromptDemo`.

```rust
// What goes with the prompt, chosen at the top of the box before anything is
// sent: here how much of a document, from a menu. The button says what it
// chooses and what is chosen, for the eye and for a screen reader.
{
    let scopes = ["选中的内容", "整篇文档", "不带文档"];
    let scope = self.prompt_demo.scope;
    let view = cx.weak_entity();
    PromptInput::new(&self.prompt_demo.scoped)
        .context(
            Button::new("prompt-scope")
                .ghost()
                .small()
                .icon(if scope == 2 {
                    IconName::FileX
                } else {
                    IconName::FileText
                })
                .label(scopes[scope])
                .caret()
                .tooltip("发送时带上什么")
                .accessibility_label(format!("带上：{}", scopes[scope]))
                .dropdown_menu(move |menu, _, _| {
                    scopes.into_iter().enumerate().fold(menu, |menu, (place, label)| {
                        let view = view.clone();
                        menu.item(MenuItem::new(label).checked(place == scope).on_click(
                            move |_, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.prompt_demo.scope = place;
                                    cx.notify();
                                })
                                .ok();
                            },
                        ))
                    })
                }),
        )
}
```

### `prompt_conversation`: Under a conversation (page `prompt`)

Enter sends, and a made-up reply streams in while the send button stops it. Paste or drop files on the box, or press the paperclip; a long pasted text becomes a chip of its own. Type / at the start for commands (/清空对话 clears the conversation), or @ for colleagues and files, found a moment later as a server would, also by pinyin initials such as zw; Up, Down and Enter pick one.

State: `prompt_demo: pages::prompt::PromptDemo`.

```rust
// A conversation over the box. Enter sends what is written, and a made-up
// reply comes in a few words at a time, while the send button turns into a
// stop button (Esc stops too). Paste or drop files on the box, or press the
// paperclip: each one goes up for a moment before it can be sent.
v_flex()
    .w_full()
    .gap_3()
    .child(v_flex().w_full().children(self.prompt_demo.turns.iter().map(
        |turn| match turn {
            Turn::Asked { id, text, files } => {
                ChatMessage::new(("prompt-asked", *id), ChatRole::User)
                    .text(text.clone())
                    // What went with the words, under them in the bubble.
                    .when(!files.is_empty(), |message| {
                        message.child(
                            h_flex().flex_wrap().justify_end().gap_1().pt_1().children(
                                files
                                    .iter()
                                    .map(|file| Tag::outline().small().child(file.clone())),
                            ),
                        )
                    })
            }
            Turn::Answered { id, reply } => {
                ChatMessage::new(("prompt-answer", *id), ChatRole::Assistant)
                    .avatar(ChatAvatar::icon(IconName::Bot))
                    .name("助手")
                    .reply(reply)
            }
        },
    )))
    .child(
        PromptInput::new(&self.prompt_demo.prompt)
            .accessibility_label("给助手发消息")
            // The send button is a stop button while this is true.
            .running(self.prompt_demo.replying)
            .attach_button(true)
            .tool(
                Button::new("prompt-model")
                    .ghost()
                    .small()
                    .label("快速模型")
                    .caret(),
            ),
    )
```

## `crates/gallery/src/pages/ribbon.rs`

```rust
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::*;
use neo_ui::ribbon::{Backstage, BackstageItem, Ribbon, RibbonButton, RibbonGallery, RibbonGalleryItem, RibbonGroup, RibbonSplitButton, RibbonTab, ribbon_row, ribbon_rows};
use neo_ui::{Button, Checkbox, DropdownMenu as _, Select, SelectSize, with_shortcut};
```

### `ribbon_backstage`: Backstage (page `ribbon`)

What the File tab opens. A page item shows its page under its name; a command runs at once. The back arrow and Escape go back to the document.

State: `backstage_open: bool`, `backstage_focus: FocusHandle`, `backstage_page: SharedString`.

```rust
div()
    .id("demo-backstage-frame")
    .w_full()
    .h(rems(22.))
    .border_1()
    .border_color(cx.theme().border)
    .rounded_md()
    .overflow_hidden()
    .child(if self.backstage_open {
        Backstage::new("demo-backstage")
            .focus(&self.backstage_focus)
            .item(BackstageItem::page("open", "打开").icon(IconName::FolderOpen))
            .item(BackstageItem::page("info", "信息").icon(IconName::Info))
            .item(
                BackstageItem::command(
                    "save",
                    "保存",
                    cx.listener(|this, _, _, cx| {
                        this.ribbon_said = "保存了".into();
                        cx.notify();
                    }),
                )
                .icon(IconName::Save)
                .tooltip(with_shortcut("保存", "Ctrl+S")),
            )
            .separator()
            .item(BackstageItem::page("export", "导出").icon(IconName::FileOutput))
            .selected(self.backstage_page.clone())
            .on_select(cx.listener(|this, page: &SharedString, _, cx| {
                this.backstage_page = page.clone();
                cx.notify();
            }))
            .on_back({
                let gallery = cx.entity().downgrade();
                move |_, cx| {
                    let _ = gallery.update(cx, |this, cx| {
                        this.backstage_open = false;
                        cx.notify();
                    });
                }
            })
            .child(match self.backstage_page.as_ref() {
                "open" => v_flex()
                    .gap_2()
                    .items_start()
                    .child("最近使用的文档")
                    .child(Button::new("demo-browse").outline().icon(IconName::FolderOpen).label("浏览…"))
                    .into_any_element(),
                "info" => div().child("文档的属性").into_any_element(),
                _ => Button::new("demo-pdf").primary().label("创建 PDF").into_any_element(),
            })
            .into_any_element()
    } else {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child("文档")
            .child(
                Button::new("demo-backstage-open")
                    .outline()
                    .label("文件")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.backstage_open = true;
                        window.focus(&this.backstage_focus, cx);
                        cx.notify();
                    })),
            )
            .into_any_element()
    })
```

### `ribbon_buttons`: Large and split buttons (page `ribbon`)

A large button is as tall as the group and may open a menu. A split button's body runs the command; its arrow opens the choices. Side by side, their icons stand on one line and their names on another.

```rust
h_flex()
    .items_start()
    .gap_6()
    .child(RibbonButton::new("big-picture", IconName::ImagePlus, "图片").tooltip("插入图片…"))
    .child(
        RibbonButton::new("big-margins", IconName::Proportions, "页边距")
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item("常规")
                    .item("窄")
                    .separator()
                    .item("自定义页边距…")
            }),
    )
    .child(
        RibbonSplitButton::new("big-paste", IconName::ClipboardPaste, "粘贴")
            .large()
            .arrow_label("粘贴选项")
            .menu(|menu, _, _| {
                menu.item("保留源格式").item("只保留文本")
            }),
    )
    .child(
        ribbon_rows()
            .child(
                RibbonSplitButton::new("small-colour", IconName::Baseline, "字体颜色")
                    .arrow_label("字体颜色选项")
                    .menu(|menu, _, _| menu.item("红色").item("蓝色")),
            )
            .child(
                RibbonSplitButton::new("small-highlight", IconName::Highlighter, "文本突出显示颜色")
                    .arrow_label("突出显示颜色选项")
                    .menu(|menu, _, _| menu.item("黄色").item("无颜色")),
            ),
    )
```

### `ribbon_gallery`: Gallery (page `ribbon`)

A row of choices with the current one marked; the button at its end shows them all.

State: `ribbon_style: SharedString`.

```rust
RibbonGallery::new("demo-styles", "样式")
    .visible(4)
    .items(
        ["正文", "无间隔", "标题 1", "标题 2", "标题", "副标题", "引用", "强调"]
            .into_iter()
            .map(|name| RibbonGalleryItem::new(name, name)),
    )
    .selected(Some(self.ribbon_style.clone()))
    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
        this.ribbon_style = id.clone();
        cx.notify();
    }))
```

### `ribbon_gallery_icons`: Gallery of icons (page `ribbon`)

Each choice is an icon over its name, as a slide transition's are. The name is what a screen reader says. When the current choice is further along, the row moves along to show it. Rest the pointer on a choice to see its name in a tooltip.

State: `ribbon_transition: SharedString`.

```rust
RibbonGallery::new("demo-transitions", "切换效果")
    .visible(6)
    .items(
        [
            ("无", IconName::Ban),
            ("淡出", IconName::Blend),
            ("推进", IconName::ArrowRightToLine),
            ("擦除", IconName::Eraser),
            ("分割", IconName::SquareSplitHorizontal),
            ("揭开", IconName::PanelRightOpen),
            ("覆盖", IconName::PanelLeftClose),
            ("闪光", IconName::Zap),
        ]
        .into_iter()
        .map(|(name, icon)| RibbonGalleryItem::new(name, name).icon(icon)),
    )
    .selected(Some(self.ribbon_transition.clone()))
    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
        this.ribbon_transition = id.clone();
        cx.notify();
    }))
```

### `ribbon_narrow`: In a narrow window (page `ribbon`)

Groups that do not fit fold into a button named after them, the last first; the button opens the same commands.

State: `fruits: Rc<[SelectOption<SharedString>]>`, `fruit: SharedString`.

```rust
div().w(rems(22.)).border_1().border_color(cx.theme().border).child(
    Ribbon::new("narrow-ribbon")
        .tab(RibbonTab::new("home", "开始"))
        .selected("home")
        .group(
            RibbonGroup::new("clipboard", "剪贴板")
                .icon(IconName::Clipboard)
                .child(RibbonButton::new("narrow-paste", IconName::ClipboardPaste, "粘贴")),
        )
        .group(
            RibbonGroup::new("font", "字体").icon(IconName::Type).child(
                ribbon_rows()
                    .child(
                        ribbon_row().child(
                            Select::new("narrow-fruit", self.fruits.clone())
                                .selected(Some(self.fruit.clone()))
                                .size(SelectSize::Compact)
                                .accessibility_label("水果")
                                .on_change(cx.listener(|this, fruit: &SharedString, _, cx| {
                                    this.fruit = fruit.clone();
                                    cx.notify();
                                }))
                                .w(rems(9.)),
                        ),
                    )
                    .child(
                        ribbon_row()
                            .child(Button::new("narrow-bold").ghost().compact().icon(IconName::Bold).tooltip("加粗"))
                            .child(Button::new("narrow-italic").ghost().compact().icon(IconName::Italic).tooltip("倾斜")),
                    ),
            ),
        )
        .group(
            RibbonGroup::new("editing", "编辑")
                .icon(IconName::Search)
                .child(RibbonButton::new("narrow-find", IconName::Search, "查找"))
                .child(RibbonButton::new("narrow-replace", IconName::Replace, "替换")),
        ),
)
```

### `ribbon_tabs`: Tabs, groups and folding (page `ribbon`)

The File tab runs its own command; a contextual tab shows in the accent color while it applies. Double-click a tab to fold the ribbon to its tabs; click one to see its commands for the moment.

State: `ribbon_in_table: bool`, `ribbon_tab: SharedString`, `ribbon_folded: bool`, `ribbon_said: SharedString`.

```rust
v_flex()
    .w_full()
    .gap_3()
    .child(
        Ribbon::new("demo-ribbon")
            .tab(RibbonTab::app("file", "文件"))
            .tab(RibbonTab::new("home", "开始"))
            .tab(RibbonTab::new("insert", "插入"))
            .tab(RibbonTab::new("table", "表布局").contextual().hidden(!self.ribbon_in_table))
            .selected(self.ribbon_tab.clone())
            .collapsed(self.ribbon_folded)
            .collapse_shortcut("Ctrl+F1")
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.ribbon_tab = id.clone();
                cx.notify();
            }))
            .on_app(cx.listener(|this, _, _, cx| {
                this.ribbon_said = "打开了“文件”".into();
                cx.notify();
            }))
            .on_collapse(cx.listener(|this, folded: &bool, _, cx| {
                this.ribbon_folded = *folded;
                cx.notify();
            }))
            .groups(match self.ribbon_tab.as_ref() {
                "home" => vec![
                    RibbonGroup::new("clipboard", "剪贴板")
                        .icon(IconName::Clipboard)
                        .child(
                            RibbonButton::new("demo-paste", IconName::ClipboardPaste, "粘贴")
                                .tooltip(with_shortcut("粘贴", "Ctrl+V"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.ribbon_said = "粘贴".into();
                                    cx.notify();
                                })),
                        )
                        .child(
                            ribbon_rows()
                                .child(ribbon_row().child(
                                    Button::new("demo-cut").ghost().compact().icon(IconName::Scissors).label("剪切"),
                                ))
                                .child(ribbon_row().child(
                                    Button::new("demo-copy").ghost().compact().icon(IconName::Copy).label("复制"),
                                ))
                                .child(ribbon_row().child(
                                    Button::new("demo-painter").ghost().compact().icon(IconName::Paintbrush).label("格式刷"),
                                )),
                        ),
                    RibbonGroup::new("paragraph", "段落")
                        .icon(IconName::Pilcrow)
                        .launcher(
                            "段落设置",
                            cx.listener(|this, _, _, cx| {
                                this.ribbon_said = "打开了“段落”对话框".into();
                                cx.notify();
                            }),
                        )
                        .child(
                            ribbon_rows()
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-bullets").ghost().compact().icon(IconName::List).tooltip("项目符号"))
                                        .child(Button::new("demo-numbers").ghost().compact().icon(IconName::ListOrdered).tooltip("编号")),
                                )
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-left").ghost().compact().icon(IconName::TextAlignStart).tooltip("左对齐").selected(true))
                                        .child(Button::new("demo-center").ghost().compact().icon(IconName::TextAlignCenter).tooltip("居中")),
                                ),
                        ),
                    RibbonGroup::new("editing", "编辑").icon(IconName::Search).child(
                        ribbon_rows()
                            .child(ribbon_row().child(
                                Button::new("demo-find").ghost().compact().icon(IconName::Search).label("查找"),
                            ))
                            .child(ribbon_row().child(
                                Button::new("demo-replace").ghost().compact().icon(IconName::Replace).label("替换"),
                            ))
                            .child(ribbon_row().child(
                                Button::new("demo-select").ghost().compact().icon(IconName::SquareDashedMousePointer).label("选择"),
                            )),
                    ),
                ],
                "insert" => vec![RibbonGroup::new("pages", "页面").child(
                    RibbonButton::new("demo-page-break", IconName::FilePlus, "分页"),
                )],
                _ => vec![RibbonGroup::new("rows", "行和列").child(
                    RibbonButton::new("demo-row-above", IconName::BetweenHorizontalStart, "在上方插入"),
                )],
            }),
    )
    .child(
        h_flex()
            .gap_4()
            .items_center()
            .child(
                Checkbox::new("demo-in-table")
                    .label("光标在表格里")
                    .checked(self.ribbon_in_table)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.ribbon_in_table = *checked;
                        if !*checked && this.ribbon_tab.as_ref() == "table" {
                            this.ribbon_tab = "home".into();
                        }
                        cx.notify();
                    })),
            )
            .child(self.ribbon_said.clone()),
    )
```

## `crates/gallery/src/pages/shell.rs`

```rust
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, v_flex};
use gpui_kit::*;
use neo_ui::Button;
use neo_ui::chrome::{Breadcrumb, EntityHeader, EntityIcon, HeroBanner, Kpi, KpiStrip, SectionHeader, Sparkline, StatusIndicator, TaskRow, TaskStatus};
use neo_ui::settings::{About, AboutLink};
```

### `about_page`: About page (page `about`)

The app passes in its name, version, links and legal lines; the page lays them out.

```rust
About::new(app_icon(), "neo-ui Gallery", env!("CARGO_PKG_VERSION"))
    .website_url("https://github.com/EggFine/neo-ui")
    .website_label("github.com/EggFine/neo-ui")
    .legal(
        vec!["neo-ui 和这个展示程序都按 GPL-3.0-only 发布。".into()],
        vec![AboutLink::new(
            "license",
            "许可证",
            "https://github.com/EggFine/neo-ui/blob/main/LICENSE",
        )],
        vec![],
    )
```

### `entity_header`: Entity header (page `headers`)

The top of a detail page, with its status, version and actions.

```rust
EntityHeader::new(
    "示例项目",
    EntityIcon::monogram("示例项目", cx.theme().primary),
)
.breadcrumb(Breadcrumb::new("全部项目"))
.status(StatusIndicator::new(cx.theme().success).tooltip("运行中"))
.core_tag("v1.2.0")
.metadata("3 分钟前更新")
.primary_action(
    Button::new("run").primary().icon(IconName::Play).label("运行"),
)
.secondary_action(
    Button::new("more").ghost().icon(IconName::Ellipsis).tooltip("更多"),
)
```

### `hero_banner`: Hero banner (page `headers`)

The first thing on a home page.

```rust
HeroBanner::new("欢迎回来")
    .eyebrow("今天")
    .subtitle("继续上次的工作，或者从一个新项目开始。")
    .primary_cta(Button::new("hero-continue").primary().label("继续"))
    .secondary_cta(Button::new("hero-new").outline().label("新建项目"))
```

### `kpi_strip`: Figures (page `metrics`)

A few figures side by side; a sparkline shows how one has moved.

```rust
KpiStrip::new(vec![
    Kpi::new("cpu", "处理器", "23%")
        .subtext("8 核")
        .sparkline(Sparkline::new(
            "cpu-trend",
            vec![12., 18., 15., 22., 30., 26., 23.],
            cx.theme().primary,
        )),
    Kpi::new("memory", "内存", "5.2 GB").subtext("共 16 GB"),
    Kpi::new("players", "在线", "12")
        .subtext("上限 20")
        .accent(cx.theme().success),
])
```

### `section_header`: Section header (page `headers`)

The heading over a run of cards, with actions on the right.

```rust
SectionHeader::new("最近使用")
    .subtitle("按打开时间排列")
    .action(Button::new("see-all").ghost().small().label("查看全部"))
```

### `sparkline`: Sparkline (page `metrics`)

A line of recent values, scaled to the largest.

```rust
div().w(rems(16.)).child(
    Sparkline::new(
        "traffic",
        vec![3., 5., 4., 8., 6., 9., 12., 10., 14., 11.],
        cx.theme().primary,
    )
    .height(px(48.))
    .fill_alpha(0.18),
)
```

### `task_rows`: Task rows (page `metrics`)

A task at work shows its progress, speed and time left; a failed one says why.

```rust
v_flex()
    .w_full()
    .child(
        TaskRow::new("download", TaskStatus::Running, "下载资源包")
            .subtitle("assets.zip")
            .progress(Some(41.))
            .bytes_text("12.4 MB / 30 MB")
            .speed_text("2.1 MB/s")
            .eta_text("8 秒"),
    )
    .child(
        TaskRow::new("verify", TaskStatus::Completed, "校验文件")
            .subtitle("1,204 个文件"),
    )
    .child(
        TaskRow::new("upload", TaskStatus::Failed, "上传备份")
            .error_text("服务器拒绝了连接"),
    )
```

## `crates/gallery/src/pages/start.rs`

```rust
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{BASE, BODY, CAPTION, CONTROL, CONTROL_LG, CONTROL_SM, CONTROL_XS, FAST, HEADING, Look, SLOW, SLOWER, card, radius_lg, radius_md, radius_sm, radius_xl};
use neo_look::{Accent, Mode, Motion, Scale, Tone};
use neo_ui::RevealOrigin;
use neo_ui::settings::{Appearance, Picked};
```

### `tokens_colours`: Colors (page `tokens`)

Read them from the theme, never write them out; they change with the look.

```rust
h_flex().flex_wrap().gap_4().children(
    [
        ("background", cx.theme().background),
        ("card", neo_look::card(cx)),
        ("muted", cx.theme().muted),
        ("border", cx.theme().border),
        ("primary", cx.theme().primary),
        ("secondary", cx.theme().secondary),
        ("danger", cx.theme().danger),
        ("warning", neo_look::warning(cx)),
        ("success", cx.theme().success),
    ]
    .map(|(name, colour)| {
        v_flex()
            .gap_1()
            .child(
                div()
                    .size_12()
                    .rounded(radius_lg(cx))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(colour),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(name),
            )
    }),
)
```

### `tokens_controls`: Control heights (page `tokens`)

Buttons, fields and selects of one size stand level beside each other.

```rust
h_flex().items_end().gap_3().children(
    [
        ("CONTROL_XS", CONTROL_XS),
        ("CONTROL_SM", CONTROL_SM),
        ("CONTROL", CONTROL),
        ("CONTROL_LG", CONTROL_LG),
    ]
    .map(|(name, height)| {
        h_flex()
            .h(height)
            .px_3()
            .rounded(radius_md(cx))
            .border_1()
            .border_color(cx.theme().border)
            .text_xs()
            .child(name)
    }),
)
```

### `tokens_motion`: Durations (page `tokens`)

Hover and press take FAST; things that open and move take BASE or SLOW.

```rust
h_flex().gap_3().children(
    [("FAST", FAST), ("BASE", BASE), ("SLOW", SLOW), ("SLOWER", SLOWER)].map(
        |(name, duration)| {
            v_flex()
                .px_3()
                .py_2()
                .rounded(radius_md(cx))
                .bg(cx.theme().muted)
                .child(div().text_xs().font_medium().child(name))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("{} ms", duration.as_millis())),
                )
        },
    ),
)
```

### `tokens_radii`: Corners (page `tokens`)

Four steps, all following the roundness chosen in the look.

```rust
h_flex().gap_4().children(
    [
        ("radius_sm", radius_sm(cx)),
        ("radius_md", radius_md(cx)),
        ("radius_lg", radius_lg(cx)),
        ("radius_xl", radius_xl(cx)),
    ]
    .map(|(name, radius)| {
        v_flex()
            .gap_1()
            .child(
                div()
                    .size_16()
                    .rounded(radius)
                    .bg(cx.theme().primary.opacity(0.18))
                    .border_1()
                    .border_color(cx.theme().primary),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(name),
            )
    }),
)
```

### `tokens_type`: Type sizes (page `tokens`)

In rem, so they grow with the interface size.

```rust
v_flex()
    .gap_2()
    .child(div().text_size(HEADING).font_semibold().child("HEADING 标题"))
    .child(div().text_size(BODY).child("BODY 正文：界面上大多数文字的大小。"))
    .child(
        div()
            .text_size(CAPTION)
            .text_color(cx.theme().muted_foreground)
            .child("CAPTION 说明：数量、第二行、注释。"),
    )
```

## `crates/gallery/src/pages/status.rs`

```rust
use std::time::Duration;
use gpui_kit::assets::IconName;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_ui::{Button, ClearFiltersButton, Confirm, EmptyState, ErrorState, FEEDBACK_DEBOUNCE, InlineErrorAlert, Progress, Question, SaveBar, Switch, Tag, Toast, format_shortcut_chord, kbd};
```

### `confirm_ask`: Confirm (page `saving`)

Ask only before what cannot be undone, and name it in the button.

State: `deleted: bool`.

```rust
h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("delete")
            .danger()
            .icon(IconName::Trash)
            .label("删除文件…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Confirm::new("删除这个文件？", "删除", "取消")
                    .detail("删除后无法恢复。")
                    .dangerous()
                    .ask(window, cx, move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.deleted = true;
                            cx.notify();
                        });
                    });
            })),
    )
    .when(self.deleted, |row| row.child("已删除"))
```

### `empty_inline`: Inline (page `states`)

Inside a list that filters found nothing, with a way to clear them.

```rust
EmptyState::new("没有匹配的结果")
    .inline()
    .icon(IconName::SearchX)
    .description("换个关键词试试。")
    .action(ClearFiltersButton::new("clear").on_click(|_, _, _| {}))
```

### `empty_state`: Empty state (page `states`)

Say what would be here, and how to get it there.

```rust
EmptyState::new("还没有收藏")
    .icon(IconName::Star)
    .description("在列表里点星标，收藏的内容会出现在这里。")
    .action(Button::new("browse").outline().label("去看看"))
```

### `error_state`: Error state (page `states`)

What went wrong in plain words, and a retry that shows it is at work.

State: `retrying: bool`.

```rust
ErrorState::new("加载失败")
    .detail("连接超时，请检查网络后重试。")
    .retrying(self.retrying)
    .on_retry(
        "retry",
        cx.listener(|this, _, _, cx| {
            this.retrying = true;
            this.after(Duration::from_millis(1200), cx, |this, _| {
                this.retrying = false;
            });
        }),
    )
```

### `inline_alert`: Inline error (page `states`)

For an error that belongs to one part of a page.

State: `retrying: bool`.

```rust
InlineErrorAlert::new("save-failed")
    .title("保存失败")
    .detail("磁盘空间不足，腾出空间后再试一次。")
    .retrying(self.retrying)
    .on_retry(cx.listener(|this, _, _, cx| {
        this.retrying = true;
        this.after(Duration::from_millis(1200), cx, |this, _| {
            this.retrying = false;
        });
    }))
```

### `kbd_keys`: Keys (page `tags`)

format_shortcut_chord writes a chord the way the system does.

```rust
h_flex()
    .gap_3()
    .child(kbd("Ctrl+K", cx))
    .child(kbd(format_shortcut_chord("Ctrl+Shift+P"), cx))
    .child(kbd("Esc", cx))
```

### `progress_kinds`: Working, failed and paused (page `progress`)

Loading runs a piece along the bar when nobody can say how far.

```rust
v_flex()
    .w(rems(22.))
    .gap_4()
    .child(Progress::new("working").accessibility_label("准备中").loading(true))
    .child(Progress::new("failed").accessibility_label("失败").value(72.).danger())
    .child(Progress::new("paused").accessibility_label("已暂停").value(35.).muted())
```

### `progress_value`: How far (page `progress`)

The value is out of a hundred.

State: `progress: f32`.

```rust
v_flex()
    .w(rems(22.))
    .gap_3()
    .child(
        Progress::new("upload")
            .accessibility_label("上传")
            .value(self.progress * 100.),
    )
    .child(
        h_flex()
            .gap_2()
            .child(
                Button::new("less")
                    .outline()
                    .small()
                    .icon(IconName::Minus)
                    .tooltip("减少")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.progress = (this.progress - 0.1).max(0.);
                        cx.notify();
                    })),
            )
            .child(
                Button::new("more")
                    .outline()
                    .small()
                    .icon(IconName::Plus)
                    .tooltip("增加")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.progress = (this.progress + 0.1).min(1.);
                        cx.notify();
                    })),
            )
            .child(format!("{:.0}%", self.progress * 100.)),
    )
```

### `question_ask`: Question (page `saving`)

For more answers than yes and no, such as Save, Don't save and Cancel. Name what each one does, and say which answer Escape gives.

State: `close_answer: Option<&'static str>`.

```rust
h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("close-document")
            .outline()
            .label("关闭文档…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Question::new("要保存对“季度报告”的更改吗？")
                    .detail("不保存，这次的更改就会丢失。")
                    .primary("保存")
                    .danger("不保存")
                    .answer("取消")
                    .escape(2)
                    .ask(window, cx, move |answer, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.close_answer = Some(["保存", "不保存", "取消"][answer]);
                            cx.notify();
                        });
                    });
            })),
    )
    .when_some(self.close_answer, |row, answer| row.child(format!("回答：{answer}")))
```

### `save_bar`: Save bar (page `saving`)

Rises when there are unsaved changes; after saving it says so for a moment.

State: `dirty: bool`, `saving: bool`, `just_saved: bool`.

```rust
// The bar floats at the bottom of the nearest relative container.
v_flex()
    .relative()
    .w_full()
    .h(rems(9.))
    .child(
        Switch::new("dirty")
            .label("有未保存的改动")
            .checked(self.dirty)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.dirty = *on;
                cx.notify();
            })),
    )
    .child(
        SaveBar::new("save-bar")
            .dirty(self.dirty)
            .saving(self.saving)
            .just_saved(self.just_saved)
            .on_save(cx.listener(|this, _, _, cx| {
                this.saving = true;
                this.after(Duration::from_millis(900), cx, |this, cx| {
                    this.saving = false;
                    this.dirty = false;
                    this.just_saved = true;
                    this.after(FEEDBACK_DEBOUNCE, cx, |this, _| {
                        this.just_saved = false;
                    });
                });
            }))
            .on_discard(cx.listener(|this, _, _, cx| {
                this.dirty = false;
                cx.notify();
            })),
    )
```

### `tag_kinds`: Kinds (page `tags`)

Chips are for filters people can take off; the app puts the × in.

```rust
h_flex()
    .flex_wrap()
    .gap_2()
    .child(Tag::primary().child("推荐"))
    .child(Tag::secondary().child("测试版"))
    .child(Tag::warning().child("即将过期"))
    .child(Tag::danger().child("已停用"))
    .child(Tag::outline().child("实验"))
    // A filter that can be taken off: the app puts its × in.
    .child(
        Tag::chip().pr_0p5().child("筛选条件").child(
            Button::new("chip-remove")
                .ghost()
                .compact()
                .size(rems(1.))
                .icon(IconName::X)
                .tooltip("移除筛选条件")
                .on_click(|_, window, cx| {
                    Toast::info("移除：应用在这里去掉这个筛选条件").show(window, cx)
                }),
        ),
    )
```

### `tag_small`: Small (page `tags`)

Beside a name in a list row.

```rust
h_flex()
    .gap_2()
    .child(Tag::primary().small().child("新"))
    .child(Tag::secondary().small().child("v1.2"))
    .child(Tag::outline().small().child("只读"))
```

## `crates/gallery/src/pages/text.rs`

```rust
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use neo_ui::{ComboBox, ComboFilter, Input, PageTab, PageTabs, PageTabsVariant, SearchField, Select, SelectSize, Switch, Textarea};
```

### `combobox_font_size`: Font size (page `combobox`)

Numeric: the text is selected as the field takes the focus, and Up and Down step to the next size. A size the owner refuses keeps the text and says why.

State: `font_sizes: Rc<[SharedString]>`, `font_size: SharedString`.

```rust
{
    let view = cx.weak_entity();
    let named = self.font_sizes.clone();
    ComboBox::new("font-size", self.font_size.clone())
        .suggestions(self.font_sizes.clone())
        .numeric(true)
        .size(SelectSize::Compact)
        .accessibility_label("字号")
        .on_commit(move |text, _, cx| {
            let text = text.trim();
            let fits = named.iter().any(|size| size.as_ref() == text)
                || text.parse::<f32>().is_ok_and(|size| (1. ..=409.).contains(&size));
            if !fits {
                return Err("请输入 1 到 409 之间的数字".into());
            }
            view.update(cx, |this, cx| {
                this.font_size = text.to_string().into();
                cx.notify();
            })
            .ok();
            Ok(())
        })
        .w(rems(5.))
}
```

### `combobox_name_box`: Name box (page `combobox`)

As Excel's. Suggestions that start with what is typed; Enter goes there.

State: `cell_name: SharedString`, `range_names: Rc<[SharedString]>`.

```rust
{
    let view = cx.weak_entity();
    v_flex()
        .gap_2()
        .child(
            ComboBox::new("name-box", self.cell_name.clone())
                .suggestions(self.range_names.clone())
                .filter(ComboFilter::Prefix)
                .size(SelectSize::Small)
                .accessibility_label("名称框")
                .on_commit(move |text, _, cx| {
                    if text.trim().is_empty() {
                        return Err("请输入单元格或区域的名称".into());
                    }
                    view.update(cx, |this, cx| {
                        this.cell_name = text.trim().to_uppercase().into();
                        cx.notify();
                    })
                    .ok();
                    Ok(())
                })
                .w(rems(9.)),
        )
        .child(format!("转到 {}", self.cell_name))
}
```

### `input_affixes`: Prefix, suffix and clearing (page `input`)

The clear button shows once there is text.

State: `site: Entity<InputState>`.

```rust
Input::new(&self.site)
    .accessibility_label("网址")
    .prefix(Icon::new(IconName::Globe).xsmall())
    .suffix(
        div()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child("已验证"),
    )
    .cleanable(true)
    .w(rems(22.))
```

### `input_basic`: Text field (page `input`)

The text lives in an InputState the view creates once and keeps.

State: `name: Entity<InputState>`.

```rust
Input::new(&self.name).w(rems(18.))
```

### `input_password`: Password (page `input`)

The state is created masked, so the field hides what is typed; the eye at its end shows it and hides it again, and Tab reaches it.

State: `password: Entity<InputState>`.

```rust
Input::new(&self.password)
    .accessibility_label("密码")
    .prefix(Icon::new(IconName::KeyRound).xsmall())
    // The eye at the end shows what is typed, and hides it again.
    .mask_toggle(true)
    .w(rems(18.))
```

### `search_basic`: Search field (page `search`)

Press / to jump in. The count says how many of how many match.

State: `query: Entity<InputState>`, `searching: bool`.

```rust
v_flex()
    .gap_3()
    .child(
        SearchField::new(&self.query)
            .slash_shortcut()
            .loading(self.searching)
            .counts(8, 24),
    )
    .child(
        Switch::new("searching")
            .label("正在搜索")
            .checked(self.searching)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.searching = *on;
                cx.notify();
            })),
    )
```

### `select_basic`: Select (page `select`)

As tall as a field, to stand beside one in a form.

State: `fruits: Rc<[SelectOption<SharedString>]>`, `fruit: SharedString`.

```rust
Select::new("fruit", self.fruits.clone())
    .selected(Some(self.fruit.clone()))
    .accessibility_label("水果")
    .on_change(cx.listener(|this, fruit: &SharedString, _, cx| {
        this.fruit = fruit.clone();
        cx.notify();
    }))
    .w(rems(14.))
```

### `select_fonts`: Searchable, with previews (page `select`)

As Word's font list, compact for a ribbon. Typing goes into the search, which finds 宋体 by "SimSun" too; each font is shown in itself.

State: `fonts: Rc<[SelectOption<SharedString>]>`, `font: SharedString`.

```rust
Select::new("font-picker", self.fonts.clone())
    .selected(Some(self.font.clone()))
    .searchable(true)
    .size(SelectSize::Compact)
    .menu_width(rems(14.))
    .accessibility_label("字体")
    .on_change(cx.listener(|this, font: &SharedString, _, cx| {
        this.font = font.clone();
        cx.notify();
    }))
    .w(rems(10.))
```

### `select_small`: Small select (page `select`)

As tall as the small buttons, for a toolbar.

State: `sorts: Rc<[SelectOption<SharedString>]>`, `sort: SharedString`.

```rust
Select::new("sort", self.sorts.clone())
    .selected(Some(self.sort.clone()))
    .size(SelectSize::Small)
    .accessibility_label("排序")
    .on_change(cx.listener(|this, sort: &SharedString, _, cx| {
        this.sort = sort.clone();
        cx.notify();
    }))
    .w(rems(10.))
```

### `select_typeahead`: Select of your own options (page `select`)

Select::new takes the options and the owner keeps the value. Focused, typing a name goes to it; a hint sits at the end of a row; Sunday cannot be chosen.

State: `weekdays: Rc<[SelectOption<usize>]>`, `weekday: Option<usize>`.

```rust
h_flex()
    .gap_3()
    .items_center()
    .child(
        Select::new("weekday", self.weekdays.clone())
            .selected(self.weekday)
            .placeholder("选一天")
            .accessibility_label("星期")
            .on_change(cx.listener(|this, day: &usize, _, cx| {
                this.weekday = Some(*day);
                cx.notify();
            }))
            .w(rems(12.)),
    )
    .child("聚焦后直接打字：输入 t 到周二，再按 t 到周四")
```

### `tabs_basic`: Page tabs (page `tabs`)

For the top of a page. The underline slides to the chosen tab.

State: `tab: usize`.

```rust
PageTabs::new("tabs")
    .tab(PageTab::new("overview", "概览"))
    .tab(PageTab::new("files", "文件").count(12))
    .tab(PageTab::new("logs", "日志").icon(IconName::ScrollText))
    .tab(PageTab::new("locked", "设置").disabled(true))
    .selected_index(self.tab)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.tab = *ix;
        cx.notify();
    }))
```

### `tabs_compact`: Compact (page `tabs`)

For tabs inside a page or a side panel.

State: `inner_tab: usize`.

```rust
PageTabs::new("inner-tabs")
    .variant(PageTabsVariant::Compact)
    .tab(PageTab::new("summary", "摘要"))
    .tab(PageTab::new("changes", "改动").count(3))
    .tab(PageTab::new("history", "历史"))
    .selected_index(self.inner_tab)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.inner_tab = *ix;
        cx.notify();
    }))
```

### `textarea_basic`: Textarea (page `input`)

The state sets how many rows it shows.

State: `notes: Entity<TextareaState>`.

```rust
Textarea::new(&self.notes)
    .accessibility_label("备注")
    .w(rems(26.))
```
