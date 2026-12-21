Select::new("sort", self.sorts.clone())
    .selected(Some(self.sort.clone()))
    .size(SelectSize::Small)
    .accessibility_label("排序")
    .on_change(cx.listener(|this, sort: &SharedString, _, cx| {
        this.sort = sort.clone();
        cx.notify();
    }))
    .w(rems(10.))
