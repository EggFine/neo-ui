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
                        .accessibility_label(say!("sample_text.ai_sidebar.label"))
                        .running(self.ai_sidebar.log.read(cx).replying)
                        // What goes with the prompt, in sight before it is sent.
                        .context(scope_picker(&self.ai_sidebar.log, cx))
                        .context({
                            let log = self.ai_sidebar.log.clone();
                            Button::new("ai-sidebar-answer-only")
                                .ghost()
                                .small()
                                .icon(IconName::BookOpen)
                                .label(say!("sample_text.ai_sidebar.answer_only"))
                                .tooltip(say!("sample_text.ai_sidebar.answer_only_tip"))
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
