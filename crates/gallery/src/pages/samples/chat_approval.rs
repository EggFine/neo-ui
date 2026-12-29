// A question in the conversation before the assistant does something that
// needs a yes: what will be done and sent where, and three answers. A press
// decides it once; the card then says what was chosen. A new question takes
// the keyboard's focus as it appears, and a screen reader hears it at once.
v_flex()
    .w_full()
    .gap_3()
    .child(h_flex().child(
        Button::new("approval-again")
            .label(say!("sample_text.chat_approval.again"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.approval = None;
                this.approval_round += 1;
                cx.notify();
            })),
    ))
    .child(
        ChatMessage::new("approval-answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name(say!("sample_text.chat_approval.assistant"))
            .time("10:06")
            .text(say!("sample_text.chat_approval.needs"))
            .child(
                div().pt_2().child(
                    ApprovalCard::new(
                        ("approval", self.approval_round),
                        say!("sample_text.chat_approval.send"),
                    )
                    .description(say!("sample_text.chat_approval.send_details"))
                    .decided(self.approval)
                    .focus_on_appear(self.approval_round > 0)
                    .on_decide(cx.listener(|this, choice: &ApprovalChoice, window, cx| {
                        this.approval = Some(*choice);
                        let said = match choice {
                            ApprovalChoice::Deny => say!("sample_text.chat_approval.denied"),
                            _ => say!("sample_text.chat_approval.allowed"),
                        };
                        Toast::info(said).show(window, cx);
                        cx.notify();
                    })),
                ),
            ),
    )
    .child(
        // One answered earlier, as the conversation's history keeps it.
        ApprovalCard::new("approval-earlier", say!("sample_text.chat_approval.earlier"))
            .decided(Some(ApprovalChoice::Deny)),
    )
