h_flex()
    .gap_3()
    .items_center()
    .child(
        Select::new("weekday", self.weekdays.clone())
            .selected(self.weekday)
            .placeholder("选一天")
            .accessibility_label("星期")
            .on_change(cx.listener(|this, day: &usize, _, cx| {
                this.weekday = Some(*day);
                cx.notify();
            }))
            .w(rems(12.)),
    )
    .child("聚焦后直接打字：输入 t 到周二，再按 t 到周四")
