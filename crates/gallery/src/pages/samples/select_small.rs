Select::new("sort", self.sorts.clone())
    .selected(Some(self.sort.clone()))
    .size(SelectSize::Small)
    .accessibility_label(say!("sample_text.select_small.sort"))
    .on_change(cx.listener(|this, sort: &SharedString, _, cx| {
        this.sort = sort.clone();
        cx.notify();
    }))
    .w(rems(10.))
