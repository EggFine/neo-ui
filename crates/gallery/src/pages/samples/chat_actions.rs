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
                .name(say!("sample_text.chat_actions.assistant"))
                .time("10:02")
                .text(say!("sample_text.chat_actions.retitled"))
                .copy_text(say!("sample_text.chat_actions.retitled"))
                .action(
                    ChatAction::new("undo", IconName::Undo2, say!("sample_text.chat_actions.undo"))
                        .on_click(said(say!("sample_text.chat_actions.undo_title"))),
                ),
        )
        .child(
            ChatMessage::new("actions-latest", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name(say!("sample_text.chat_actions.assistant"))
                .time("10:03")
                .markdown(say!("sample_text.chat_actions.edited"))
                .copy_text(say!("sample_text.chat_actions.edited"))
                .on_retry(said(say!("sample_text.chat_actions.retry")))
                .action(
                    ChatAction::new("undo", IconName::Undo2, say!("sample_text.chat_actions.undo"))
                        .show_label(true)
                        .disabled(undone)
                        .tooltip(if undone {
                            say!("sample_text.chat_actions.undone")
                        } else {
                            say!("sample_text.chat_actions.undo_all")
                        })
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.chat_undone = true;
                            Toast::info(say!("sample_text.chat_actions.undone_toast")).show(window, cx);
                            cx.notify();
                        })),
                )
                .action(
                    ChatAction::new("good", IconName::ThumbsUp, say!("sample_text.chat_actions.good"))
                        .on_click(said(say!("sample_text.chat_actions.thanks"))),
                )
                .latest(true),
        )
}
