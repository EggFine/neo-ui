Select::new("fruit", self.fruits.clone())
    .selected(Some(self.fruit.clone()))
    .accessibility_label(say!("sample_text.select_basic.fruit"))
    .on_change(cx.listener(|this, fruit: &SharedString, _, cx| {
        this.fruit = fruit.clone();
        cx.notify();
    }))
    .w(rems(14.))
