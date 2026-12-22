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
