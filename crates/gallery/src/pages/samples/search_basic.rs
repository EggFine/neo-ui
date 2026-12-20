v_flex()
    .w(rems(24.))
    .gap_3()
    .child(
        SearchField::new(&self.query)
            .slash_shortcut()
            .loading(self.searching)
            .counts(8, 24),
    )
    .child(
        Switch::new("searching")
            .small()
            .label("正在搜索")
            .checked(self.searching)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.searching = *on;
                cx.notify();
            })),
    )
