v_flex()
    .w_full()
    .children(
        [
            ("spelling", say!("sample_text.switch_rows.spelling"), say!("sample_text.switch_rows.spelling_note"), "2.4.0"),
            ("legacy-import", say!("sample_text.switch_rows.legacy"), say!("sample_text.switch_rows.legacy_note"), "1.0.3"),
        ]
        .into_iter()
        .enumerate()
        .map(|(place, (id, name, note, version))| {
            let on = self.plugins[place];
            let quiet = cx.theme().muted_foreground;
            h_flex()
                .w_full()
                .gap_3()
                .py_2()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(
                    Switch::new(id)
                        .accessibility_label(name)
                        .checked(on)
                        .on_click(cx.listener(move |this, on: &bool, _, cx| {
                            this.plugins[place] = *on;
                            cx.notify();
                        })),
                )
                // A row that is turned off fades; its switch still works.
                .child(
                    h_flex()
                        .flex_1()
                        .gap_3()
                        .when(!on, |faded| faded.opacity(0.5))
                        .child(
                            v_flex().flex_1().child(name).child(
                                div()
                                    .text_size(neo_look::CAPTION)
                                    .text_color(quiet)
                                    .child(note),
                            ),
                        )
                        .child(
                            div()
                                .text_size(neo_look::CAPTION)
                                .text_color(quiet)
                                .child(version),
                        ),
                )
        }),
    )
