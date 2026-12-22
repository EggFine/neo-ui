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
