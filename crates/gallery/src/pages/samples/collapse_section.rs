CollapsibleSection::new("advanced", self.advanced_open)
    .accessibility_label(say!("sample_text.collapse_section.advanced"))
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
            .label(say!("sample_text.collapse_section.advanced"))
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
            .child(Checkbox::new("verbose").label(say!("sample_text.collapse_section.verbose")))
            .child(Checkbox::new("experimental").label(say!("sample_text.collapse_section.experimental"))),
    )
