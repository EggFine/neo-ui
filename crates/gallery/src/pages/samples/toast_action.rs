h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("toast-delete")
            .danger()
            .icon(IconName::Trash)
            .label(say!("sample_text.toast_action.delete"))
            .on_click(cx.listener(|_, _, window, cx| {
                let view = cx.weak_entity();
                // It stays until it is closed or undone; Undo runs once.
                Toast::success(say!("sample_text.toast_action.deleted"))
                    .action(say!("sample_text.toast_action.undo"), move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.undone += 1;
                            cx.notify();
                        });
                    })
                    .show(window, cx);
            })),
    )
    .when(self.undone > 0, |row| {
        row.child(say!("sample_text.toast_action.undone", times = self.undone))
    })
