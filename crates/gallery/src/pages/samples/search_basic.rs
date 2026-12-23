v_flex()
    .gap_3()
    .child(
        SearchField::new(&self.query)
            .slash_shortcut()
            .loading(self.searching)
            .counts(8, 24),
    )
    .child(
        Switch::new("searching")
            .label(say!("sample_text.search_basic.searching"))
            .checked(self.searching)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.searching = *on;
                cx.notify();
            })),
    )
