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
                            say!("sample_text.split_workspace.outline"),
                            pane(say!("sample_text.split_workspace.outline"), say!("sample_text.split_workspace.outline_note")),
                        )
                        .named_pane(
                            say!("sample_text.split_workspace.editor"),
                            Split::new("editor-notes", &self.editor_notes)
                                .named_pane(
                                    say!("sample_text.split_workspace.slides"),
                                    pane(say!("sample_text.split_workspace.slides"), say!("sample_text.split_workspace.slides_note")),
                                )
                                .named_pane(
                                    say!("sample_text.split_workspace.notes"),
                                    pane(say!("sample_text.split_workspace.notes"), say!("sample_text.split_workspace.notes_note")),
                                ),
                        )
                        .named_pane(
                            say!("sample_text.split_workspace.properties"),
                            pane(say!("sample_text.split_workspace.properties"), say!("sample_text.split_workspace.properties_note")),
                        ),
                ),
        )
        .child(
            div()
                .text_size(CAPTION)
                .text_color(muted)
                .child(say!("sample_text.split_workspace.sizes", outline = outline, notes = notes)),
        )
}
