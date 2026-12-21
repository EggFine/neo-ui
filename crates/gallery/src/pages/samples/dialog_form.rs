h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("rename-open")
            .label("重命名…")
            .on_click(cx.listener(|this, _, window, cx| {
                // Made before it opens: the dialog only reads it.
                let name = this.album_name.clone();
                let view = cx.weak_entity();
                Dialog::open(window, cx, move |dialog, _, _| {
                    let (name, view) = (name.clone(), view.clone());
                    let field = Input::new(&name);
                    let save = Button::new("rename-save")
                        .primary()
                        .label("保存")
                        .on_click(move |_, window, cx| {
                            let next = name.read(cx).value().trim().to_string();
                            if next.is_empty() {
                                return;
                            }
                            let _ = view.update(cx, |this, cx| {
                                this.album = next.into();
                                cx.notify();
                            });
                            Dialog::close(window, cx);
                        });
                    dialog
                        .title("重命名相册")
                        .w(rems(26.))
                        .child(field)
                        .footer(DialogFooter::new().cancel("rename-cancel").child(save))
                });
                this.album_name.update(cx, |state, cx| state.focus(window, cx));
            })),
    )
    .child(format!("相册：{}", self.album))
