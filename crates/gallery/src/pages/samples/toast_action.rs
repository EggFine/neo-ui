h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("toast-delete")
            .danger()
            .icon(IconName::Trash)
            .label("删除 3 张照片")
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                // It stays until it is closed or undone; Undo runs once.
                let toast = Toast::success("已删除 3 张照片").action(
                    "撤销",
                    move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.undone += 1;
                            cx.notify();
                        });
                    },
                );
                window.push_notification(toast, cx);
            })),
    )
    .when(self.undone > 0, |row| {
        row.child(format!("已撤销 {} 次", self.undone))
    })
