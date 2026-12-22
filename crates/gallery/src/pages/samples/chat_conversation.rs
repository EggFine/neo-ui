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
                .text("要中途停下，不再推送，调用 finish 就行。")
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
