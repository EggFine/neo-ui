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
