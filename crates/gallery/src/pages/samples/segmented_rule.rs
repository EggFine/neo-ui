{
    let muted = cx.theme().muted_foreground;
    let caption = move |text: &'static str| {
        div()
            .text_size(neo_look::CAPTION)
            .text_color(muted)
            .child(text)
    };
    let colors = [
        ("青", 0x14b8a6),
        ("绿", 0x16a34a),
        ("蓝", 0x2563eb),
        ("紫", 0x7c3aed),
        ("橙", 0xea580c),
        ("红", 0xdc2626),
        ("粉", 0xdb2777),
        ("灰", 0x71717a),
    ];
    h_flex()
        .flex_wrap()
        .items_start()
        .gap_8()
        .child(
            v_flex()
                .gap_2()
                .child(caption("一个短值：两到五个短选项"))
                .child(
                    Segmented::new("pick-mode")
                        .joined()
                        .child("浅色")
                        .child("深色")
                        .child("跟随系统")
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
                .child(caption("切换下面显示的内容"))
                .child(
                    Segmented::new("pick-pane")
                        .trough()
                        .child("文件")
                        .child("日志")
                        .child("输出")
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
                .child(caption("选项很多，或一行放不下"))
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
