h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("delete")
            .danger()
            .icon(IconName::Trash)
            .label("删除文件…")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                Confirm::new("删除这个文件？", "删除", "取消")
                    .detail("删除后无法恢复。")
                    .dangerous()
                    .ask(window, cx, move |_, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.deleted = true;
                            cx.notify();
                        });
                    });
            })),
    )
    .when(self.deleted, |row| row.child("已删除"))
