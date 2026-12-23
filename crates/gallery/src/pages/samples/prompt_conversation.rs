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
                    .name(say!("sample_text.prompt_conversation.assistant"))
                    .reply(reply)
            }
        },
    )))
    .child(
        PromptInput::new(&self.prompt_demo.prompt)
            .accessibility_label(say!("sample_text.prompt_conversation.label"))
            // The send button is a stop button while this is true.
            .running(self.prompt_demo.replying)
            .attach_button(true)
            .tool(
                Button::new("prompt-model")
                    .ghost()
                    .small()
                    .label(say!("sample_text.prompt_conversation.model"))
                    .caret(),
            ),
    )
