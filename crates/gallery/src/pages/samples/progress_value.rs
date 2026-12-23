v_flex()
    .w(rems(22.))
    .gap_3()
    .child(
        Progress::new("upload")
            .accessibility_label(say!("sample_text.progress_value.upload"))
            .value(self.progress * 100.),
    )
    .child(
        h_flex()
            .gap_2()
            .child(
                Button::new("less")
                    .outline()
                    .small()
                    .icon(IconName::Minus)
                    .tooltip(say!("sample_text.progress_value.less"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.progress = (this.progress - 0.1).max(0.);
                        cx.notify();
                    })),
            )
            .child(
                Button::new("more")
                    .outline()
                    .small()
                    .icon(IconName::Plus)
                    .tooltip(say!("sample_text.progress_value.more"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.progress = (this.progress + 0.1).min(1.);
                        cx.notify();
                    })),
            )
            .child(format!("{:.0}%", self.progress * 100.)),
    )
