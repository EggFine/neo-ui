// A short conversation: the person's words on the right, the replies across
// the column, a note about the conversation and a reply that failed. Each
// action here only says what it would do.
{
    let answer = say!("sample_text.chat_conversation.answer");
    let said = |what: &'static str| {
        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            Toast::info(what).show(window, cx);
        }
    };
    v_flex()
        .w_full()
        .child(
            ChatMessage::new("chat-ask", ChatRole::User)
                .text(say!("sample_text.chat_conversation.question"))
                .time("9:41")
                .full_time(say!("sample_text.chat_conversation.full_time"))
                .copy_text(say!("sample_text.chat_conversation.question"))
                .on_copied(|_, window, cx| Toast::info(say!("sample_text.chat_conversation.question_copied")).show(window, cx))
                .on_edit(said(say!("sample_text.chat_conversation.edit"))),
        )
        .child(
            ChatMessage::new("chat-answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name(say!("sample_text.chat_conversation.assistant"))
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
                .text(say!("sample_text.chat_conversation.stop"))
                .copy_text(answer)
                .on_copied(|_, window, cx| Toast::info(say!("sample_text.chat_conversation.reply_copied")).show(window, cx))
                .on_retry(said(say!("sample_text.chat_conversation.retry"))),
        )
        .child(
            ChatMessage::new("chat-note", ChatRole::System)
                .text(say!("sample_text.chat_conversation.faster_model"))
                .time("9:42"),
        )
        .child(
            ChatMessage::new("chat-failed", ChatRole::Error)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name(say!("sample_text.chat_conversation.assistant"))
                .time("9:42")
                .text(say!("sample_text.chat_conversation.busy"))
                .on_retry(said(say!("sample_text.chat_conversation.retry"))),
        )
}
