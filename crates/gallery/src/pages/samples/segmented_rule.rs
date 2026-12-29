{
    let muted = cx.theme().muted_foreground;
    let caption = move |text: &'static str| {
        div()
            .text_size(neo_look::CAPTION)
            .text_color(muted)
            .child(text)
    };
    let colors = [
        (say!("sample_text.segmented_rule.teal"), 0x14b8a6),
        (say!("sample_text.segmented_rule.green"), 0x16a34a),
        (say!("sample_text.segmented_rule.blue"), 0x2563eb),
        (say!("sample_text.segmented_rule.purple"), 0x7c3aed),
        (say!("sample_text.segmented_rule.orange"), 0xea580c),
        (say!("sample_text.segmented_rule.red"), 0xdc2626),
        (say!("sample_text.segmented_rule.pink"), 0xdb2777),
        (say!("sample_text.segmented_rule.gray"), 0x71717a),
    ];
    h_flex()
        .flex_wrap()
        .items_start()
        .gap_8()
        .child(
            v_flex()
                .gap_2()
                .child(caption(say!("sample_text.segmented_rule.short_value")))
                .child(
                    Segmented::new("pick-mode")
                        .joined()
                        .child(say!("sample_text.segmented_rule.light"))
                        .child(say!("sample_text.segmented_rule.dark"))
                        .child(say!("sample_text.segmented_rule.system"))
                        .selected_index(self.pick_mode)
                        .on_click(cx.listener(|this, ix: &usize, _, cx| {
                            this.pick_mode = *ix;
                            cx.notify();
                        })),
                ),
        )
        .child(
            v_flex()
                .gap_2()
                .child(caption(say!("sample_text.segmented_rule.switch_view")))
                .child(
                    Segmented::new("pick-pane")
                        .trough()
                        .child(say!("sample_text.segmented_rule.files"))
                        .child(say!("sample_text.segmented_rule.log"))
                        .child(say!("sample_text.segmented_rule.output"))
                        .selected_index(self.pick_pane)
                        .on_click(cx.listener(|this, ix: &usize, _, cx| {
                            this.pick_pane = *ix;
                            cx.notify();
                        })),
                ),
        )
        .child(
            v_flex()
                .gap_2()
                .max_w(rems(18.))
                .child(caption(say!("sample_text.segmented_rule.many")))
                .child(h_flex().flex_wrap().gap(rems(0.375)).children(
                    colors.into_iter().enumerate().map(|(place, (name, hex))| {
                        Choice::new(("pick-color", place), name)
                            .dot(div().size_2().rounded_full().bg(rgb(hex)))
                            .chosen(place == self.pick_color)
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.pick_color = place;
                                cx.notify();
                            }))
                    }),
                )),
        )
}
