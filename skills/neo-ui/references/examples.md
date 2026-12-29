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

State: `ai_sidebar: SidebarDemo`.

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
                        .accessibility_label("Message the AI assistant")
                        .running(self.ai_sidebar.log.read(cx).replying)
                        // What goes with the prompt, in sight before it is sent.
                        .context(scope_picker(&self.ai_sidebar.log, cx))
                        .context({
                            let log = self.ai_sidebar.log.clone();
                            Button::new("ai-sidebar-answer-only")
                                .ghost()
                                .small()
                                .icon(IconName::BookOpen)
                                .label("Answer only")
                                .tooltip("Only answer, and leave the document as it is")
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
                .name("Assistant")
                .time("10:02")
                .text("Changed the title to “Second quarter results”.")
                .copy_text("Changed the title to “Second quarter results”.")
                .action(
                    ChatAction::new("undo", IconName::Undo2, "Undo this change")
                        .on_click(said("Undo: the app takes the title change back here")),
                ),
        )
        .child(
            ChatMessage::new("actions-latest", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("Assistant")
                .time("10:03")
                .markdown("Made 3 changes: the second paragraph is half as long, and two typos are fixed.")
                .copy_text("Made 3 changes: the second paragraph is half as long, and two typos are fixed.")
                .on_retry(said("Retry: the app asks for this reply again here"))
                .action(
                    ChatAction::new("undo", IconName::Undo2, "Undo this change")
                        .show_label(true)
                        .disabled(undone)
                        .tooltip(if undone {
                            "This change is undone"
                        } else {
                            "Takes back this answer's 3 changes at once"
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.chat_undone = true;
                            Toast::info("Change undone").show(window, cx);
                            cx.notify();
                        })),
                )
                .action(
                    ChatAction::new("good", IconName::ThumbsUp, "Good answer")
                        .on_click(said("Thanks for the feedback")),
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
            .label("Ask again")
            .on_click(cx.listener(|this, _, _, cx| {
                this.approval = None;
                this.approval_round += 1;
                cx.notify();
            })),
    ))
    .child(
        ChatMessage::new("approval-answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("Assistant")
            .time("10:06")
            .text("To find the latest figures, I need the web search tool.")
            .child(
                div().pt_2().child(
                    ApprovalCard::new(
                        ("approval", self.approval_round),
                        "Send the 3 selected paragraphs to the search tool at example.com",
                    )
                    .description("search_web: the text goes to example.com and is kept there for 30 days.")
                    .decided(self.approval)
                    .focus_on_appear(self.approval_round > 0)
                    .on_decide(cx.listener(|this, choice: &ApprovalChoice, window, cx| {
                        this.approval = Some(*choice);
                        let said = match choice {
                            ApprovalChoice::Deny => "Not sent",
                            _ => "The app calls the tool here",
                        };
                        Toast::info(said).show(window, cx);
                        cx.notify();
                    })),
                ),
            ),
    )
    .child(
        // One answered earlier, as the conversation's history keeps it.
        ApprovalCard::new("approval-earlier", "Send the whole document to the translation tool at example.com")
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
    let answer = r#"Push each piece of text into a `MarkdownState`, and hand it to the message to draw:

~~~rust
let reply = cx.new(MarkdownState::new);
reply.update(cx, |reply, cx| reply.push(piece, cx));
~~~

Call `finish` once it is all written."#;
    let said = |what: &'static str| {
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            Toast::info(what).show(window, cx);
        }
    };
    v_flex()
        .w_full()
        .child(
            ChatMessage::new("chat-ask", ChatRole::User)
                .text("How do I show a reply while it is being written?")
                .time("9:41")
                .full_time("Tuesday, December 22, 2026, 9:41 AM")
                .copy_text("How do I show a reply while it is being written?")
                .on_copied(|_, window, cx| Toast::info("Question copied").show(window, cx))
                .on_edit(said("Edit: the app puts its own input box here")),
        )
        .child(
            ChatMessage::new("chat-answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("Assistant")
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
                .text("To stop halfway, just stop pushing; what was pushed stays.")
                .copy_text(answer)
                .on_copied(|_, window, cx| Toast::info("Reply copied").show(window, cx))
                .on_retry(said("Retry: the app asks for this reply again here")),
        )
        .child(
            ChatMessage::new("chat-note", ChatRole::System)
                .text("Switched to a faster model")
                .time("9:42"),
        )
        .child(
            ChatMessage::new("chat-failed", ChatRole::Error)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("Assistant")
                .time("9:42")
                .text("The model is busy, and this reply couldn't be finished.")
                .on_retry(said("Retry: the app asks for this reply again here")),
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
                "Replying…"
            } else {
                "Simulate a reply"
            })
            .disabled(self.chat_replying)
            .on_click(cx.listener(|this, _, _, cx| this.stream_chat_reply(cx))),
    )
    .child(
        ChatMessage::new("chat-streamed", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("Assistant")
            .reply(&self.chat_reply)
            // Thinking, before its first words: being written all the same.
            .streaming(self.chat_replying)
            .copy_text(self.chat_reply.read(cx).text().to_string())
            .on_copied(|_, window, cx| Toast::info("Reply copied").show(window, cx))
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
                "Editing…"
            } else {
                "Edit again"
            })
            .disabled(self.tool_running)
            .on_click(cx.listener(|this, _, _, cx| this.run_tool_demo(cx))),
    ))
    .child(
        ChatMessage::new("tools-answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("Assistant")
            .time("10:05")
            // What it did with its tools, over what it says.
            .tool_call(
                ToolCall::new("tool-read", "Read section 2")
                    .icon(IconName::FileSearch)
                    .status(ToolCallStatus::Done)
                    .details("read_section({\"section\": 2})\n→ 3 paragraphs, 412 words"),
            )
            .tool_call(
                ToolCall::new("tool-edit", "Made 3 edits")
                    .icon(IconName::FilePenLine)
                    .status(if self.tool_running {
                        ToolCallStatus::Running
                    } else {
                        ToolCallStatus::Done
                    })
                    .details("replace_text({\"paragraph\": 2, \"edits\": 3})"),
            )
            .tool_call(
                ToolCall::new("tool-web", "Open the report on example.com")
                    .icon(IconName::Globe)
                    .status(ToolCallStatus::failed("The assistant in the sidebar can't go online")),
            )
            .markdown("The second paragraph is half as long now, and two typos are fixed.")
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

State: `chat_log: Entity<ChatLog>`, `chat_list: Entity<neo_ui::chat::ChatListState>`.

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
                        "Replying…"
                    } else {
                        "Stream a long reply"
                    })
                    .disabled(self.chat_log.read(cx).streaming)
                    .on_click(cx.listener(|this, _, _, cx| this.stream_chat_list_reply(cx))),
            )
            .child(
                Button::new("chat-list-add")
                    .label("A new message comes")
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
                                .name("Assistant")
                                .reply(&log.reply)
                                .copy_text(log.reply.read(cx).text().to_string())
                                .latest(ix + 1 == log.lines.len()),
                            ChatRole::Assistant => message
                                .avatar(ChatAvatar::icon(IconName::Bot))
                                .name("Assistant")
                                .copy_text(line.text.clone())
                                .markdown(line.text.clone()),
                            _ => message.text(line.text.clone()),
                        }
                    }
                })
                .empty(
                    EmptyState::new("No messages yet")
                        .icon(IconName::MessagesSquare)
                        .description("Ask something, and the conversation starts here."),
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
            .label("Close document…")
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
                        .title("Save the changes to “Annual review”?")
                        .description("If you don't save, these changes are lost.")
                        .w(rems(28.))
                        // The answers weigh the same: Enter picks none.
                        .on_ok(|_, _, _| false)
                        .footer(
                            DialogFooter::new()
                                .divided()
                                .start(answer("leave-discard", "Don't save").danger())
                                .cancel("leave-cancel")
                                .child(answer("leave-save", "Save").primary()),
                        )
                });
            })),
    )
    .when(!self.answer.is_empty(), |row| {
        row.child(format!("Chosen: {}", self.answer))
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
            .label("Share album…")
            .on_click(cx.listener(|this, _, window, cx| {
                let (to, note) = (this.share_to.clone(), this.share_note.clone());
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let (to_value, view) = (to.clone(), view.clone());
                    let send = Button::new("share-send")
                        .primary()
                        .label("Share")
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
                        .title("Share “Spring outing”")
                        .w(rems(28.))
                        // A label at the top stands as far under the title
                        // as a field without one would.
                        .child(
                            fields()
                                .child(field().label("Share with").control(Input::new(&to)))
                                .child(
                                    field()
                                        .label("Message")
                                        .control(Input::new(&note))
                                        .description("They see it when they open the album."),
                                ),
                        )
                        .footer(DialogFooter::new().cancel("share-cancel").child(send))
                });
                this.share_to.update(cx, |state, cx| state.focus(window, cx));
            })),
    )
    .when(!self.shared_with.is_empty(), |row| {
        row.child(format!("Shared with: {}", self.shared_with))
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
            .label("Rename…")
            .on_click(cx.listener(|this, _, window, cx| {
                // Made before it opens: the dialog only reads it.
                let name = this.album_name.clone();
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let (name, view) = (name.clone(), view.clone());
                    let field = Input::new(&name);
                    let save = Button::new("rename-save")
                        .primary()
                        .label("Save")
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
                        .title("Rename album")
                        .w(rems(26.))
                        .child(field)
                        .footer(DialogFooter::new().cancel("rename-cancel").child(save))
                });
                this.album_name.update(cx, |state, cx| state.focus(window, cx));
            })),
    )
    .child(format!("Album: {}", self.album))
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
            .label("Loading")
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
                    .accessibility_label("Loading albums")
                    .gap_2()
                    .children(rows),
            )
        } else {
            let rows = ["Spring outing", "Graduation trip", "The cats at home"].map(|name| {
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
    .child(Spinner::new("versions-loading").small().label("Loading versions…"))
    .child(Spinner::new("upload-queued").xsmall().label("Queued, 2 ahead"))
    .child(
        // A part of a page that loads by itself.
        h_flex()
            .h(rems(6.))
            .justify_center()
            .child(Spinner::new("page-loading").label("Reading the album…")),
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
            .label("Delete 3 photos")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                // It stays until it is closed or undone; Undo runs once.
                Toast::success("3 photos deleted")
                    .action("Undo", move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.undone += 1;
                            cx.notify();
                        });
                    })
                    .show(window, cx);
            })),
    )
    .when(self.undone > 0, |row| {
        row.child(format!("Undone {} times", self.undone))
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
            .label("Success")
            .on_click(|_, window, cx| {
                Toast::success("Settings saved").show(window, cx);
            }),
    )
    .child(
        Button::new("toast-info")
            .label("Info")
            .on_click(|_, window, cx| {
                Toast::info("3 files can be updated").show(window, cx);
            }),
    )
    .child(
        Button::new("toast-warning")
            .label("Warning")
            .on_click(|_, window, cx| {
                Toast::warning("1 file couldn't be copied").show(window, cx);
            }),
    )
    .child(
        Button::new("toast-error")
            .label("Error")
            .on_click(|_, window, cx| {
                Toast::error("Not enough disk space. Free some up and try again.")
                    .title("Couldn't export")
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

State: `board: Entity<neo_ui::grid::DataGrid<Board>>`.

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
- Formula bar and name box: click the bar to edit there; type B3, B3:D7 or Budget into the box to go there.
- Copy and fill: Ctrl+C, Ctrl+X and Ctrl+V, as Excel's text; drag the square at the selection's corner to fill (here it repeats what is selected; an app fills by its own rules), back inside to clear, or double-click it to fill down as far as the column beside goes.
- Filters: the header row has filter buttons (the filter of Over is on, and the numbers of the rows it keeps show in the accent): click one, or press Alt+Down on its cell.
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
            .child(format!("Selected {}", neo_ui::grid::a1_range(picked.bounds())))
            .child(format!("Active cell {}", neo_ui::grid::a1_cell(picked.active())))
            .child(format!("Zoom {:.0}%", grid.zoom() * 100.))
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
            .label("New")
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item(MenuItem::new("Document"))
                    .item(MenuItem::new("Spreadsheet"))
                    .item(MenuItem::new("Presentation"))
            }),
    )
    // It copies, then says so for a moment.
    .child(CopyButton::new("copy-invite", "NEO-UI-2026").tooltip("Copy invite code"))
    .child(
        CopyButton::new("copy-version", "neo-ui Gallery 0.1.1")
            .outline()
            .label("Copy version info"),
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
            .label("Click me")
            .on_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            })),
    )
    .child(format!("Clicked {} times", self.clicks))
```

### `button_icons`: With icons (page `button`)

A button with only an icon needs a tooltip that says what it does.

```rust
h_flex()
    .gap_2()
    .child(Button::new("download").primary().icon(IconName::Download).label("Download"))
    .child(Button::new("refresh").outline().icon(IconName::RefreshCw).label("Refresh"))
    .child(Button::new("settings").ghost().icon(IconName::Settings).tooltip("Settings"))
    .child(Button::new("trash").ghost().icon(IconName::Trash).tooltip("Delete"))
```

### `button_sizes`: Sizes (page `button`)

Small in toolbars and dense rows; large for the one action a page is about.

```rust
h_flex()
    .items_center()
    .gap_2()
    .child(Button::new("xs").outline().xsmall().label("Extra small"))
    .child(Button::new("sm").outline().small().label("Small"))
    .child(Button::new("md").outline().label("Default"))
    .child(Button::new("lg").outline().large().label("Large"))
```

### `button_states`: States (page `button`)

Loading keeps the button's width, so nothing beside it moves.

```rust
h_flex()
    .gap_2()
    .child(Button::new("off").primary().label("Unavailable").disabled(true))
    .child(Button::new("busy").outline().label("Submitting").loading(true))
    .child(Button::new("on").outline().label("Selected").selected(true))
```

### `button_variants`: Variants (page `button`)

Danger is for what removes something; filled danger for what cannot be undone.

```rust
h_flex()
    .flex_wrap()
    .gap_2()
    .child(Button::new("primary").primary().label("Save"))
    .child(Button::new("secondary").secondary().label("Later"))
    .child(Button::new("outline").outline().label("Export"))
    .child(Button::new("ghost").ghost().label("Cancel"))
    .child(Button::new("danger").danger().label("Remove"))
    .child(Button::new("danger-filled").danger_filled().label("Delete"))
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
                .label("All done")
                .checked(all)
                .indeterminate(done > 0 && !all)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.chores = [!all; 3];
                    cx.notify();
                })),
        )
        .children(["Wash the dishes", "Take out the trash", "Water the plants"].into_iter().enumerate().map(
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
            .label("I have read and agree")
            .checked(self.agree)
            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                this.agree = *checked;
                cx.notify();
            })),
    )
    .child(Checkbox::new("locked").label("Can't be changed").checked(true).disabled(true))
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
                    .label("Fill color")
                    .caret(),
            )
            .p_2()
            .child(
                ColourMenu::new("fill-colour-menu")
                    .theme(theme_shades(&neo_look::theme_colours()))
                    .standard(neo_look::standard_colours())
                    .recent(self.fill_recent.clone())
                    .none("No fill")
                    .more("More colors…")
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
            .accessibility_label("Tab color")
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
    .child("List")
    .child("Grid")
    .child("Board")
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
    .child("Automatic")
    .description("The version the project asks for")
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
            .child("Compact")
            .child("Standard")
            .child("Roomy")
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
    .child_with(Icon::new(IconName::List).xsmall(), "List")
    .child_with(Icon::new(IconName::LayoutGrid).xsmall(), "Grid")
    .child_with(Icon::new(IconName::Columns2).xsmall(), "Columns")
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
        ("Teal", 0x14b8a6),
        ("Green", 0x16a34a),
        ("Blue", 0x2563eb),
        ("Purple", 0x7c3aed),
        ("Orange", 0xea580c),
        ("Red", 0xdc2626),
        ("Pink", 0xdb2777),
        ("Gray", 0x71717a),
    ];
    h_flex()
        .flex_wrap()
        .items_start()
        .gap_8()
        .child(
            v_flex()
                .gap_2()
                .child(caption("One short value: two to five short options"))
                .child(
                    Segmented::new("pick-mode")
                        .joined()
                        .child("Light")
                        .child("Dark")
                        .child("System")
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
                .child(caption("Switches what shows below"))
                .child(
                    Segmented::new("pick-pane")
                        .trough()
                        .child("Files")
                        .child("Log")
                        .child("Output")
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
                .child(caption("Many options, or more than fit on a line"))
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
            .accessibility_label("Volume")
            .on_change(cx.listener(|this, volume: &f32, _, cx| {
                this.volume = *volume;
                cx.notify();
            })),
    )
    .child(format!("Volume {:.0}", self.volume))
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
            .accessibility_label("Brightness")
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
            .label("Wi-Fi")
            .checked(self.wifi)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.wifi = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("airplane")
            .label("Airplane mode")
            .checked(self.airplane)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.airplane = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("managed")
            .label("Set by your administrator")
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
            ("spelling", "Spell check", "Marks misspelled words as you type", "2.4.0"),
            ("legacy-import", "Legacy import", "Opens files from before 2019", "1.0.3"),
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
            .fit("page-width", "Page width")
            .fit("whole-page", "Whole page")
            .on_change(cx.listener(|this, percent: &f32, _, cx| {
                this.zoom = *percent;
                cx.notify();
            }))
            .on_fit(cx.listener(|this, fit: &SharedString, _, cx| {
                this.zoom = if fit.as_ref() == "page-width" { 140. } else { 80. };
                cx.notify();
            })),
    )
    .child(format!("The document is shown at {:.0}%", self.zoom))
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
            .fit_button("fit-slide", "Fit the slide to the window")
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
            .label("Show the slider")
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
    .accessibility_label("Advanced options")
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
            .label("Advanced options")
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
            .child(Checkbox::new("verbose").label("Keep a detailed log"))
            .child(Checkbox::new("experimental").label("Turn on experimental features")),
    )
```

### `field_basic`: Field (page `form`)

A label over the control and a description under it.

State: `name: Entity<InputState>`.

```rust
field()
    .label("Display name")
    .description("The name others see. You can change it at any time.")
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
        .label("Wi-Fi")
        .description("Connect to networks nearby")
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
field_set("Connection")
    .child(
        fields()
            .child(field().label("Address").control(Input::new(&self.site)))
            .child(field().label("Password").control(Input::new(&self.password))),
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
        ["Weekly report.knd", "Budget.kns", "Launch event.knp"]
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
                                .child("Changed yesterday"),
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
        SettingRow::new("Check for updates automatically")
            .note("Downloads a new version in the background and installs it the next time you start.")
            .control(
                Switch::new("auto-update")
                    .accessibility_label("Check for updates automatically")
                    .checked(self.wifi)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.wifi = *on;
                        cx.notify();
                    })),
            )
            .wide(true),
    )
    .child(
        SettingRow::new("Density")
            .note("The row spacing of lists and tables.")
            .control(
                Segmented::new("row-density")
                    .child("Compact")
                    .child("Standard")
                    .child("Roomy")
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
                            "Outline",
                            pane("Outline", "Drag the divider on the right. Drag it half again past the narrowest and it folds away; double-click the divider to open it again."),
                        )
                        .named_pane(
                            "Editor",
                            Split::new("editor-notes", &self.editor_notes)
                                .named_pane(
                                    "Slides",
                                    pane("Slides", "When the window widens, this is what widens; the panes at its sides keep their width."),
                                )
                                .named_pane(
                                    "Notes",
                                    pane("Notes", "Drag the divider up or down, or Tab to it and move it with the up and down arrows."),
                                ),
                        )
                        .named_pane(
                            "Properties",
                            pane("Properties", "Home and End make it narrowest or widest, Enter folds or opens it, and with Shift it moves further at a time."),
                        ),
                ),
        )
        .child(
            div()
                .text_size(CAPTION)
                .text_color(muted)
                .child(format!("Outline width {outline}, notes height {notes}")),
        )
}
```

### `surfaces`: Surfaces (page `containers`)

Inset sinks into the page; floating rises over it.

```rust
v_flex()
    .w_full()
    .gap_4()
    .child(inset(cx).p_4().child("inset: set into the page, for what matters less."))
    .child(separator(cx))
    .child(floating(cx).p_4().child("floating: over the content, as a popup is."))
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
    r#"## Version 0.3

This release is about **starting faster**, with a few small changes:

- Cold starts take half the time
- Tables can be sorted by column
- The border of `Select` in a dark look is fixed

| Platform | Status |
| --- | --- |
| Windows | Released |
| macOS | In testing |

Read the [migration guide](https://neo-ui.dev/upgrade) before you upgrade.

~~~rust
let reply = cx.new(MarkdownState::new);
reply.update(cx, |reply, cx| reply.push("Hello", cx));
~~~
"#,
)
// A link does only this: here, say where it would go.
.on_link_click(|url, window, cx| {
    Toast::info(format!("Would open {url}")).show(window, cx);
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
                "Replying…"
            } else {
                "Simulate a reply"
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
                .label("Change the color")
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
    .child("Full")
    .child("Reduced")
    .child("Off")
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
            .label("Next card")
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
                    .child(div().font_semibold().child(format!("Card {}", self.card + 1)))
                    .child(div().text_sm().child("When the card changes, the new one fades in from below.")),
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
                .children([(IconName::House, "Home"), (IconName::Search, "Search"), (IconName::Settings, "Settings")].map(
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
                .label(if self.demo_folded { "Expand" } else { "Collapse" })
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
    .label(if cx.theme().is_dark() { "Switch to light from here" } else { "Switch to dark from here" })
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
        .tabs((1..=30).map(|key| SheetTab::new(key, format!("Week {key}"))))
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
                        return Err("A name can't be empty or longer than 31 characters, or hold : \\ / ? * [ ]".into());
                    }
                    let taken = this.sheets.iter().any(|(other, kept, _)| {
                        *other != key && kept.to_lowercase() == name.to_lowercase()
                    });
                    if taken {
                        return Err("There is already a sheet with that name".into());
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
            menu.item(MenuItem::new("Rename").on_click(move |_, _, cx| {
                rename
                    .update(cx, |this, cx| {
                        this.sheet_renaming = Some(key);
                        cx.notify();
                    })
                    .ok();
            }))
            .separator()
            .item(MenuItem::new("Tab color: green").on_click(move |_, _, cx| {
                colour
                    .update(cx, |this, cx| {
                        if let Some(sheet) = this.sheets.iter_mut().find(|sheet| sheet.0 == key) {
                            sheet.2 = Some(neo_look::standard_colours()[5]);
                        }
                        cx.notify();
                    })
                    .ok();
            }))
            .item(MenuItem::new("No color").on_click(move |_, _, cx| {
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
            .child(format!("{} selected", chosen.len()))
            .children(current.map(|key| format!("Current: slide {key}")))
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
        .child(format!("Right-click here, and the menu opens at that point: {said}"))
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
                        menu.item(MenuItem::new("Cut").on_click(did("Cut")))
                            .item(MenuItem::new("Copy").on_click(did("Copy")))
                            .item(MenuItem::new("Paste").on_click(did("Paste")))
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
    let orders = ["Name", "Date modified", "Size"];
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
        .child(format!("Right-click here. Sorted by: {}", orders[sort]))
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
            menu.label("Sort by")
                .item(order(0))
                .item(order(1))
                .item(order(2))
                .separator()
                .submenu("New", |menu, _, _| menu.item("Folder").item("Text document"))
                .item(MenuItem::new("Refresh").icon(IconName::RefreshCw))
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
        menu.accessibility_label("Quarterly report.docx")
            .item(
                MenuItem::new("Open")
                    .icon(IconName::FolderOpen)
                    .hint("Double-click")
                    .on_click(did("Open")),
            )
            .item(
                MenuItem::new("Export")
                    .icon(IconName::Download)
                    .description("Save as PDF or plain text")
                    .on_click(did("Export")),
            )
            .item(MenuItem::new("Share").icon(IconName::Share2).disabled(true))
            .separator()
            .item(
                MenuItem::new("Delete")
                    .icon(IconName::Trash)
                    .danger()
                    .on_click(did("Delete")),
            )
    };
    h_flex()
        .items_center()
        .gap_3()
        .child("Quarterly report.docx")
        .child(
            more_button("report-more")
                .small()
                .dropdown_menu_with_anchor(Anchor::TopRight, menu),
        )
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child(format!("Last chosen: {}", self.menu_said)),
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
    let layouts = ["List", "Grid", "Cards"];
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
        .title("View")
        .trigger(
            Button::new("view-options-trigger")
                .outline()
                .small()
                .icon(IconName::SlidersHorizontal)
                .label("View"),
        )
        .child(
            v_flex()
                .w(rems(14.))
                .gap_3()
                .child(
                    Switch::new("show-hidden")
                        .label("Show hidden files")
                        .checked(self.popover_hidden)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.popover_hidden = *on;
                            cx.notify();
                        })),
                )
                .child(
                    Switch::new("show-sizes")
                        .label("Show file sizes")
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
        .title("Rename")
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
                .label("Rename"),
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
                                .label("Cancel")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.popover_open = false;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("rename-save")
                                .primary()
                                .small()
                                .label("Save")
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
            .tooltip("Bold"),
    )
    .child(
        div()
            .id("tip-long-name")
            .w(rems(10.))
            .truncate()
            .child("Fourth quarter 2026 work summary (final).docx")
            .tooltip(tooltip("Fourth quarter 2026 work summary (final).docx")),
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
    .child("Node online")
    .tooltip(|window, cx| {
        Tooltip::element(|_, cx| {
            v_flex()
                .py_1()
                .gap_0p5()
                .child(div().font_weight(FontWeight::MEDIUM).child("3 / 20 people online"))
                .child(
                    div()
                        .text_size(CAPTION)
                        .text_color(cx.theme().muted_foreground)
                        .child("32 ms latency, up for 6 hours"),
                )
        })
        .accessibility_label("3 / 20 people online, 32 ms latency, up for 6 hours")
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
        Tooltip::new("Save before you publish")
            .shortcut("Ctrl+S")
            .build(window, cx)
    })
    .child(
        Button::new("publish")
            .primary()
            .label("Publish")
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

State: `prompt_demo: PromptDemo`.

```rust
// What the app says about each attachment: going up (with how far, when it
// knows), failed (with why, and a button to try again), or ready. Nothing is
// sent while one is going up or has failed. Backspace in the empty box takes
// the last one away.
PromptInput::new(&self.prompt_demo.chips).attach_button(true)
```

### `prompt_context`: What goes with the prompt (page `prompt`)

A row at the top of the box holds the app's own choice, here how much of the document to send, from a menu. It is in sight before anything is sent, and Tab meets it before the words.

State: `prompt_demo: PromptDemo`.

```rust
// What goes with the prompt, chosen at the top of the box before anything is
// sent: here how much of a document, from a menu. The button says what it
// chooses and what is chosen, for the eye and for a screen reader.
{
    let scopes = ["Selection", "Whole document", "No document"];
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
                .tooltip("What to send with it")
                .accessibility_label(format!("Send with it: {}", scopes[scope]))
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

Enter sends, and a made-up reply streams in while the send button stops it. Paste or drop files on the box, or press the paperclip; a long pasted text becomes a chip of its own. Type / at the start for commands (/clear clears the conversation), or @ for colleagues and files, found a moment later as a server would, also by pinyin initials such as zw; Up, Down and Enter pick one.

State: `prompt_demo: PromptDemo`.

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
                    .name("Assistant")
                    .reply(reply)
            }
        },
    )))
    .child(
        PromptInput::new(&self.prompt_demo.prompt)
            .accessibility_label("Message the assistant")
            // The send button is a stop button while this is true.
            .running(self.prompt_demo.replying)
            .attach_button(true)
            .tool(
                Button::new("prompt-model")
                    .ghost()
                    .small()
                    .label("Fast model")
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
            .item(BackstageItem::page("open", "Open").icon(IconName::FolderOpen))
            .item(BackstageItem::page("info", "Info").icon(IconName::Info))
            .item(
                BackstageItem::command(
                    "save",
                    "Save",
                    cx.listener(|this, _, _, cx| {
                        this.ribbon_said = "Saved".into();
                        cx.notify();
                    }),
                )
                .icon(IconName::Save)
                .tooltip(with_shortcut("Save", "Ctrl+S")),
            )
            .separator()
            .item(BackstageItem::page("export", "Export").icon(IconName::FileOutput))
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
                    .child("Recent documents")
                    .child(Button::new("demo-browse").outline().icon(IconName::FolderOpen).label("Browse…"))
                    .into_any_element(),
                "info" => div().child("The document's properties").into_any_element(),
                _ => Button::new("demo-pdf").primary().label("Create PDF").into_any_element(),
            })
            .into_any_element()
    } else {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child("Document")
            .child(
                Button::new("demo-backstage-open")
                    .outline()
                    .label("File")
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
    .child(RibbonButton::new("big-picture", IconName::ImagePlus, "Picture").tooltip("Insert a picture…"))
    .child(
        RibbonButton::new("big-margins", IconName::Proportions, "Margins")
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item("Normal")
                    .item("Narrow")
                    .separator()
                    .item("Custom margins…")
            }),
    )
    .child(
        RibbonSplitButton::new("big-paste", IconName::ClipboardPaste, "Paste")
            .large()
            .arrow_label("Paste options")
            .menu(|menu, _, _| {
                menu.item("Keep source formatting").item("Keep text only")
            }),
    )
    .child(
        ribbon_rows()
            .child(
                RibbonSplitButton::new("small-colour", IconName::Baseline, "Font color")
                    .arrow_label("Font color options")
                    .menu(|menu, _, _| menu.item("Red").item("Blue")),
            )
            .child(
                RibbonSplitButton::new("small-highlight", IconName::Highlighter, "Text highlight color")
                    .arrow_label("Highlight color options")
                    .menu(|menu, _, _| menu.item("Yellow").item("No color")),
            ),
    )
```

### `ribbon_gallery`: Gallery (page `ribbon`)

A row of choices with the current one marked; the button at its end shows them all.

State: `ribbon_style: SharedString`.

```rust
RibbonGallery::new("demo-styles", "Styles")
    .visible(4)
    .items(
        [
            ("normal", "Normal"),
            ("no-spacing", "No spacing"),
            ("heading-1", "Heading 1"),
            ("heading-2", "Heading 2"),
            ("title", "Title"),
            ("subtitle", "Subtitle"),
            ("quote", "Quote"),
            ("emphasis", "Emphasis"),
        ]
        .into_iter()
        // A style is kept by its id: the names follow the language.
        .map(|(id, name)| RibbonGalleryItem::new(id, name)),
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
RibbonGallery::new("demo-transitions", "Transitions")
    .visible(6)
    .items(
        [
            ("none", "None", IconName::Ban),
            ("fade", "Fade", IconName::Blend),
            ("push", "Push", IconName::ArrowRightToLine),
            ("wipe", "Wipe", IconName::Eraser),
            ("split", "Split", IconName::SquareSplitHorizontal),
            ("reveal", "Reveal", IconName::PanelRightOpen),
            ("cover", "Cover", IconName::PanelLeftClose),
            ("flash", "Flash", IconName::Zap),
        ]
        .into_iter()
        .map(|(id, name, icon)| RibbonGalleryItem::new(id, name).icon(icon)),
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
        .tab(RibbonTab::new("home", "Home"))
        .selected("home")
        .group(
            RibbonGroup::new("clipboard", "Clipboard")
                .icon(IconName::Clipboard)
                .child(RibbonButton::new("narrow-paste", IconName::ClipboardPaste, "Paste")),
        )
        .group(
            RibbonGroup::new("font", "Font").icon(IconName::Type).child(
                ribbon_rows()
                    .child(
                        ribbon_row().child(
                            Select::new("narrow-fruit", self.fruits.clone())
                                .selected(Some(self.fruit.clone()))
                                .size(SelectSize::Compact)
                                .accessibility_label("Fruit")
                                .on_change(cx.listener(|this, fruit: &SharedString, _, cx| {
                                    this.fruit = fruit.clone();
                                    cx.notify();
                                }))
                                .w(rems(9.)),
                        ),
                    )
                    .child(
                        ribbon_row()
                            .child(Button::new("narrow-bold").ghost().compact().icon(IconName::Bold).tooltip("Bold"))
                            .child(Button::new("narrow-italic").ghost().compact().icon(IconName::Italic).tooltip("Italic")),
                    ),
            ),
        )
        .group(
            RibbonGroup::new("editing", "Editing")
                .icon(IconName::Search)
                .child(RibbonButton::new("narrow-find", IconName::Search, "Find"))
                .child(RibbonButton::new("narrow-replace", IconName::Replace, "Replace")),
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
            .tab(RibbonTab::app("file", "File"))
            .tab(RibbonTab::new("home", "Home"))
            .tab(RibbonTab::new("insert", "Insert"))
            .tab(RibbonTab::new("table", "Table layout").contextual().hidden(!self.ribbon_in_table))
            .selected(self.ribbon_tab.clone())
            .collapsed(self.ribbon_folded)
            .collapse_shortcut("Ctrl+F1")
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.ribbon_tab = id.clone();
                cx.notify();
            }))
            .on_app(cx.listener(|this, _, _, cx| {
                this.ribbon_said = "Opened “File”".into();
                cx.notify();
            }))
            .on_collapse(cx.listener(|this, folded: &bool, _, cx| {
                this.ribbon_folded = *folded;
                cx.notify();
            }))
            .groups(match self.ribbon_tab.as_ref() {
                "home" => vec![
                    RibbonGroup::new("clipboard", "Clipboard")
                        .icon(IconName::Clipboard)
                        .child(
                            RibbonButton::new("demo-paste", IconName::ClipboardPaste, "Paste")
                                .tooltip(with_shortcut("Paste", "Ctrl+V"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.ribbon_said = "Paste".into();
                                    cx.notify();
                                })),
                        )
                        .child(
                            ribbon_rows()
                                .child(ribbon_row().child(
                                    Button::new("demo-cut").ghost().compact().icon(IconName::Scissors).label("Cut"),
                                ))
                                .child(ribbon_row().child(
                                    Button::new("demo-copy").ghost().compact().icon(IconName::Copy).label("Copy"),
                                ))
                                .child(ribbon_row().child(
                                    Button::new("demo-painter").ghost().compact().icon(IconName::Paintbrush).label("Format painter"),
                                )),
                        ),
                    RibbonGroup::new("paragraph", "Paragraph")
                        .icon(IconName::Pilcrow)
                        .launcher(
                            "Paragraph settings",
                            cx.listener(|this, _, _, cx| {
                                this.ribbon_said = "Opened the “Paragraph” dialog".into();
                                cx.notify();
                            }),
                        )
                        .child(
                            ribbon_rows()
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-bullets").ghost().compact().icon(IconName::List).tooltip("Bullets"))
                                        .child(Button::new("demo-numbers").ghost().compact().icon(IconName::ListOrdered).tooltip("Numbering")),
                                )
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-left").ghost().compact().icon(IconName::TextAlignStart).tooltip("Align left").selected(true))
                                        .child(Button::new("demo-center").ghost().compact().icon(IconName::TextAlignCenter).tooltip("Center")),
                                ),
                        ),
                    RibbonGroup::new("editing", "Editing").icon(IconName::Search).child(
                        ribbon_rows()
                            .child(ribbon_row().child(
                                Button::new("demo-find").ghost().compact().icon(IconName::Search).label("Find"),
                            ))
                            .child(ribbon_row().child(
                                Button::new("demo-replace").ghost().compact().icon(IconName::Replace).label("Replace"),
                            ))
                            .child(ribbon_row().child(
                                Button::new("demo-select").ghost().compact().icon(IconName::SquareDashedMousePointer).label("Select"),
                            )),
                    ),
                ],
                "insert" => vec![RibbonGroup::new("pages", "Pages").child(
                    RibbonButton::new("demo-page-break", IconName::FilePlus, "Page break"),
                )],
                _ => vec![RibbonGroup::new("rows", "Rows and columns").child(
                    RibbonButton::new("demo-row-above", IconName::BetweenHorizontalStart, "Insert above"),
                )],
            }),
    )
    .child(
        h_flex()
            .gap_4()
            .items_center()
            .child(
                Checkbox::new("demo-in-table")
                    .label("The cursor is in a table")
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
        vec!["neo-ui and this gallery are released under GPL-3.0-only.".into()],
        vec![AboutLink::new(
            "license",
            "License",
            "https://github.com/EggFine/neo-ui/blob/main/LICENSE",
        )],
        vec![],
    )
```

### `entity_header`: Entity header (page `headers`)

The top of a detail page, with its status, version and actions.

```rust
EntityHeader::new(
    "Sample project",
    EntityIcon::monogram("Sample project", cx.theme().primary),
)
.breadcrumb(Breadcrumb::new("All projects"))
.status(StatusIndicator::new(cx.theme().success).tooltip("Running"))
.core_tag("v1.2.0")
.metadata("Updated 3 minutes ago")
.primary_action(
    Button::new("run").primary().icon(IconName::Play).label("Run"),
)
.secondary_action(
    Button::new("more").ghost().icon(IconName::Ellipsis).tooltip("More"),
)
```

### `hero_banner`: Hero banner (page `headers`)

The first thing on a home page.

```rust
HeroBanner::new("Welcome back")
    .eyebrow("Today")
    .subtitle("Pick up where you left off, or start a new project.")
    .primary_cta(Button::new("hero-continue").primary().label("Continue"))
    .secondary_cta(Button::new("hero-new").outline().label("New project"))
```

### `kpi_strip`: Figures (page `metrics`)

A few figures side by side; a sparkline shows how one has moved.

```rust
KpiStrip::new(vec![
    Kpi::new("cpu", "Processor", "23%")
        .subtext("8 cores")
        .sparkline(Sparkline::new(
            "cpu-trend",
            vec![12., 18., 15., 22., 30., 26., 23.],
            cx.theme().primary,
        )),
    Kpi::new("memory", "Memory", "5.2 GB").subtext("16 GB in all"),
    Kpi::new("players", "Online", "12")
        .subtext("Up to 20")
        .accent(cx.theme().success),
])
```

### `section_header`: Section header (page `headers`)

The heading over a run of cards, with actions on the right.

```rust
SectionHeader::new("Recent")
    .subtitle("By when they were opened")
    .action(Button::new("see-all").ghost().small().label("See all"))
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
        TaskRow::new("download", TaskStatus::Running, "Download the assets")
            .subtitle("assets.zip")
            .progress(Some(41.))
            .bytes_text("12.4 MB / 30 MB")
            .speed_text("2.1 MB/s")
            .eta_text("8 s"),
    )
    .child(
        TaskRow::new("verify", TaskStatus::Completed, "Check the files")
            .subtitle("1,204 files"),
    )
    .child(
        TaskRow::new("upload", TaskStatus::Failed, "Upload the backup")
            .error_text("The server refused the connection"),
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
    .child(div().text_size(HEADING).font_semibold().child("HEADING: a title"))
    .child(div().text_size(BODY).child("BODY: the size of most text in an interface."))
    .child(
        div()
            .text_size(CAPTION)
            .text_color(cx.theme().muted_foreground)
            .child("CAPTION: counts, second lines, notes."),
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
            .label("Delete file…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Confirm::new("Delete this file?", "Delete", "Cancel")
                    .detail("Once it is deleted, it can't be brought back.")
                    .dangerous()
                    .ask(window, cx, move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.deleted = true;
                            cx.notify();
                        });
                    });
            })),
    )
    .when(self.deleted, |row| row.child("Deleted"))
```

### `empty_inline`: Inline (page `states`)

Inside a list that filters found nothing, with a way to clear them.

```rust
EmptyState::new("No matches")
    .inline()
    .icon(IconName::SearchX)
    .description("Try other words.")
    .action(ClearFiltersButton::new("clear").on_click(|_, _, _| {}))
```

### `empty_state`: Empty state (page `states`)

Say what would be here, and how to get it there.

```rust
EmptyState::new("No favorites yet")
    .icon(IconName::Star)
    .description("Star something in a list, and it shows up here.")
    .action(Button::new("browse").outline().label("Browse"))
```

### `error_state`: Error state (page `states`)

What went wrong in plain words, and a retry that shows it is at work.

State: `retrying: bool`.

```rust
ErrorState::new("Couldn't load")
    .detail("The connection timed out. Check the network and try again.")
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
    .title("Couldn't save")
    .detail("Not enough disk space. Free some up and try again.")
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
    .child(Progress::new("working").accessibility_label("Preparing").loading(true))
    .child(Progress::new("failed").accessibility_label("Failed").value(72.).danger())
    .child(Progress::new("paused").accessibility_label("Paused").value(35.).muted())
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
            .accessibility_label("Upload")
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
                    .tooltip("Less")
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
                    .tooltip("More")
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
            .label("Close document…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Question::new("Save the changes to “Quarterly report”?")
                    .detail("Unless you save, these changes are lost.")
                    .primary("Save")
                    .danger("Don't save")
                    .answer("Cancel")
                    .escape(2)
                    .ask(window, cx, move |answer, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.close_answer = Some(["Save", "Don't save", "Cancel"][answer]);
                            cx.notify();
                        });
                    });
            })),
    )
    .when_some(self.close_answer, |row, answer| row.child(format!("Answer: {answer}")))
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
            .label("Unsaved changes")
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
    .child(Tag::primary().child("Recommended"))
    .child(Tag::secondary().child("Beta"))
    .child(Tag::warning().child("Expiring soon"))
    .child(Tag::danger().child("Disabled"))
    .child(Tag::outline().child("Experimental"))
    // A filter that can be taken off: the app puts its × in.
    .child(
        Tag::chip().pr_0p5().child("Filter").child(
            Button::new("chip-remove")
                .ghost()
                .compact()
                .size(rems(1.))
                .icon(IconName::X)
                .tooltip("Remove the filter")
                .on_click(|_, window, cx| {
                    Toast::info("Remove: the app takes this filter off here").show(window, cx)
                }),
        ),
    )
```

### `tag_small`: Small (page `tags`)

Beside a name in a list row.

```rust
h_flex()
    .gap_2()
    .child(Tag::primary().small().child("New"))
    .child(Tag::secondary().small().child("v1.2"))
    .child(Tag::outline().small().child("Read-only"))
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
        .accessibility_label("Font size")
        .on_commit(move |text, _, cx| {
            let text = text.trim();
            let fits = named.iter().any(|size| size.as_ref() == text)
                || text.parse::<f32>().is_ok_and(|size| (1. ..=409.).contains(&size));
            if !fits {
                return Err("Enter a number from 1 to 409".into());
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
                .accessibility_label("Name box")
                .on_commit(move |text, _, cx| {
                    if text.trim().is_empty() {
                        return Err("Enter the name of a cell or range".into());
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
        .child(format!("Go to {}", self.cell_name))
}
```

### `input_affixes`: Prefix, suffix and clearing (page `input`)

The clear button shows once there is text.

State: `site: Entity<InputState>`.

```rust
Input::new(&self.site)
    .accessibility_label("Web address")
    .prefix(Icon::new(IconName::Globe).xsmall())
    .suffix(
        div()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .child("Verified"),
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
    .accessibility_label("Password")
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
            .label("Searching")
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
    .accessibility_label("Fruit")
    .on_change(cx.listener(|this, fruit: &SharedString, _, cx| {
        this.fruit = fruit.clone();
        cx.notify();
    }))
    .w(rems(14.))
```

### `select_fonts`: Searchable, with previews (page `select`)

As Word's font list, compact for a ribbon. Typing goes into the search, which finds SimSun by its Chinese name and "Songti" too; each font is shown in itself.

State: `fonts: Rc<[SelectOption<SharedString>]>`, `font: SharedString`.

```rust
Select::new("font-picker", self.fonts.clone())
    .selected(Some(self.font.clone()))
    .searchable(true)
    .size(SelectSize::Compact)
    .menu_width(rems(14.))
    .accessibility_label("Font")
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
    .accessibility_label("Sort")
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
            .placeholder("Pick a day")
            .accessibility_label("Weekday")
            .on_change(cx.listener(|this, day: &usize, _, cx| {
                this.weekday = Some(*day);
                cx.notify();
            }))
            .w(rems(12.)),
    )
    .child("Focus it and type: t goes to Tuesday, and t again to Thursday")
```

### `tabs_basic`: Page tabs (page `tabs`)

For the top of a page. The underline slides to the chosen tab.

State: `tab: usize`.

```rust
PageTabs::new("tabs")
    .tab(PageTab::new("overview", "Overview"))
    .tab(PageTab::new("files", "Files").count(12))
    .tab(PageTab::new("logs", "Logs").icon(IconName::ScrollText))
    .tab(PageTab::new("locked", "Settings").disabled(true))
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
    .tab(PageTab::new("summary", "Summary"))
    .tab(PageTab::new("changes", "Changes").count(3))
    .tab(PageTab::new("history", "History"))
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
    .accessibility_label("Notes")
    .w(rems(26.))
```
