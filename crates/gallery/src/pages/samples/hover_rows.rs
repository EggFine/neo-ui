v_flex()
    .w_full()
    .gap_px()
    .children(
        [say!("sample_text.hover_rows.weekly"), say!("sample_text.hover_rows.budget"), say!("sample_text.hover_rows.launch")]
            .into_iter()
            .enumerate()
            .map(|(ix, name)| {
                let row = HoverRow::new(("recent-file", ix), window, cx)
                    .surface(RowSurface::Page)
                    .selected(self.recent == ix)
                    .focusable()
                    .aria_label(name)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.recent = ix;
                        cx.notify();
                    }));
                // When it was changed shows while the pointer is over the row.
                let hover = row.hover_state();
                row.h(CONTROL)
                    .px_3()
                    .gap_2()
                    .child(Icon::new(IconName::FileText).size_4())
                    .child(div().flex_1().min_w_0().truncate().child(name))
                    .when(hover.hovered, |row| {
                        row.child(
                            div()
                                .text_size(CAPTION)
                                .opacity(hover.progress)
                                .child(say!("sample_text.hover_rows.changed")),
                        )
                    })
            }),
    )
