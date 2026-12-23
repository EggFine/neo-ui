div().w(rems(26.)).child(
    SheetTabs::new("many-sheets")
        .tabs((1..=30).map(|key| SheetTab::new(key, say!("sample_text.sheet_tabs_many.week", key = key))))
        .active(self.many_active)
        .on_select({
            let view = cx.weak_entity();
            move |key, _, cx| {
                view.update(cx, |this, cx| {
                    this.many_active = key;
                    cx.notify();
                })
                .ok();
            }
        }),
)
