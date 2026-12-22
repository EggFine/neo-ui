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
