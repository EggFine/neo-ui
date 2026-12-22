{
    let muted = cx.theme().muted_foreground;
    let pane = |title: &'static str, note: &'static str| {
        v_flex()
            .size_full()
            .p_3()
            .gap_1()
            .child(div().font_weight(FontWeight::MEDIUM).child(title))
            .child(div().text_size(CAPTION).text_color(muted).child(note))
    };
    let (outline, notes) = (
        self.workspace.read(cx).open_size(0).unwrap_or_default(),
        self.editor_notes.read(cx).open_size(1).unwrap_or_default(),
    );
    v_flex()
        .w_full()
        .gap_2()
        .child(
            div()
                .w_full()
                .h(rems(24.))
                .rounded(radius_lg(cx))
                .border_1()
                .border_color(cx.theme().border)
                .overflow_hidden()
                .child(
                    Split::new("workspace", &self.workspace)
                        .named_pane(
                            "大纲",
                            pane("大纲", "拖动右边的分隔条；拖得比最窄还窄一半就收起，双击分隔条再打开。"),
                        )
                        .named_pane(
                            "编辑区",
                            Split::new("editor-notes", &self.editor_notes)
                                .named_pane(
                                    "幻灯片",
                                    pane("幻灯片", "窗口变宽时变宽的是这里，两边的窗格宽度不变。"),
                                )
                                .named_pane(
                                    "备注",
                                    pane("备注", "上下拖动分隔条，或者按 Tab 到它上面，用上下方向键移动。"),
                                ),
                        )
                        .named_pane(
                            "属性",
                            pane("属性", "Home 和 End 让它最窄或最宽，Enter 收起或打开，加 Shift 一次移动更多。"),
                        ),
                ),
        )
        .child(
            div()
                .text_size(CAPTION)
                .text_color(muted)
                .child(format!("大纲宽 {outline}，备注高 {notes}")),
        )
}
