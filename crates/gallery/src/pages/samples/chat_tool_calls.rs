// What the AI did with its tools while it answered, each on one compact line
// over its reply: under way, done, or failed and why. One with details opens
// under the pointer, Enter or Space, and a screen reader hears once when one
// it saw running ends.
v_flex()
    .w_full()
    .gap_3()
    .child(h_flex().child(
        Button::new("tool-run")
            .label(if self.tool_running {
                say!("sample_text.chat_tool_calls.editing")
            } else {
                say!("sample_text.chat_tool_calls.again")
            })
            .disabled(self.tool_running)
            .on_click(cx.listener(|this, _, _, cx| this.run_tool_demo(cx))),
    ))
    .child(
        ChatMessage::new("tools-answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name(say!("sample_text.chat_tool_calls.assistant"))
            .time("10:05")
            // What it did with its tools, over what it says.
            .tool_call(
                ToolCall::new("tool-read", say!("sample_text.chat_tool_calls.read"))
                    .icon(IconName::FileSearch)
                    .status(ToolCallStatus::Done)
                    .details(say!("sample_text.chat_tool_calls.read_details")),
            )
            .tool_call(
                ToolCall::new("tool-edit", say!("sample_text.chat_tool_calls.edited"))
                    .icon(IconName::FilePenLine)
                    .status(if self.tool_running {
                        ToolCallStatus::Running
                    } else {
                        ToolCallStatus::Done
                    })
                    .details("replace_text({\"paragraph\": 2, \"edits\": 3})"),
            )
            .tool_call(
                ToolCall::new("tool-web", say!("sample_text.chat_tool_calls.web"))
                    .icon(IconName::Globe)
                    .status(ToolCallStatus::failed(say!("sample_text.chat_tool_calls.offline"))),
            )
            .markdown(say!("sample_text.chat_tool_calls.answer"))
            .latest(true),
    )
