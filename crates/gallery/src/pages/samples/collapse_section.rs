CollapsibleSection::new("advanced", self.advanced_open)
    .accessibility_label("高级选项")
    .w_full()
    .header(
        Button::new("advanced-toggle")
            .ghost()
            .small()
            .icon(if self.advanced_open {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .label("高级选项")
            .accessibility_expanded(self.advanced_open)
            .on_click(cx.listener(|this, _, _, cx| {
                this.advanced_open = !this.advanced_open;
                cx.notify();
            })),
    )
    .content(
        v_flex()
            .gap_2()
            .pt_2()
            .pl_6()
            .child(Checkbox::new("verbose").label("记录详细日志"))
            .child(Checkbox::new("experimental").label("启用实验功能")),
    )
