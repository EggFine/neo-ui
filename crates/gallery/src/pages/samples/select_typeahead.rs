h_flex()
    .gap_3()
    .items_center()
    .child(
        Select::new("weekday", self.weekdays.clone())
            .selected(self.weekday)
            .placeholder(say!("sample_text.select_typeahead.placeholder"))
            .accessibility_label(say!("sample_text.select_typeahead.weekday"))
            .on_change(cx.listener(|this, day: &usize, _, cx| {
                this.weekday = Some(*day);
                cx.notify();
            }))
            .w(rems(12.)),
    )
    .child(say!("sample_text.select_typeahead.hint"))
