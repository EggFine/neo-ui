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
                "正在修改…"
            } else {
                "再改一次"
            })
            .disabled(self.tool_running)
            .on_click(cx.listener(|this, _, _, cx| this.run_tool_demo(cx))),
    ))
    .child(
        ChatMessage::new("tools-answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("助手")
            .time("10:05")
            // What it did with its tools, over what it says.
            .tool_call(
                ToolCall::new("tool-read", "读取了第 2 节")
                    .icon(IconName::FileSearch)
                    .status(ToolCallStatus::Done)
                    .details("read_section({\"section\": 2})\n→ 3 段，412 字"),
            )
            .tool_call(
                ToolCall::new("tool-edit", "修改了 3 处")
                    .icon(IconName::FilePenLine)
                    .status(if self.tool_running {
                        ToolCallStatus::Running
                    } else {
                        ToolCallStatus::Done
                    })
                    .details("replace_text({\"paragraph\": 2, \"edits\": 3})"),
            )
            .tool_call(
                ToolCall::new("tool-web", "打开 example.com 上的报告")
                    .icon(IconName::Globe)
                    .status(ToolCallStatus::failed("侧栏里的助手不能上网")),
            )
            .markdown("第二段改短了一半，两个错别字也改好了。")
            .latest(true),
    )
