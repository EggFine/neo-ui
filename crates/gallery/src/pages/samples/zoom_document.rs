v_flex()
    .gap_2()
    .child(
        ZoomControl::new("zoom-document", self.zoom)
            .presets([50., 75., 100., 150., 200.])
            .fit("page-width", "页宽")
            .fit("whole-page", "整页")
            .on_change(cx.listener(|this, percent: &f32, _, cx| {
                this.zoom = *percent;
                cx.notify();
            }))
            .on_fit(cx.listener(|this, fit: &SharedString, _, cx| {
                this.zoom = if fit.as_ref() == "page-width" { 140. } else { 80. };
                cx.notify();
            })),
    )
    .child(format!("文档显示为 {:.0}%", self.zoom))
