v_flex()
    .gap_2()
    .child(
        ZoomControl::new("zoom-document", self.zoom)
            .presets([50., 75., 100., 150., 200.])
            .fit("page-width", say!("sample_text.zoom_document.page_width"))
            .fit("whole-page", say!("sample_text.zoom_document.whole_page"))
            .on_change(cx.listener(|this, percent: &f32, _, cx| {
                this.zoom = *percent;
                cx.notify();
            }))
            .on_fit(cx.listener(|this, fit: &SharedString, _, cx| {
                this.zoom = if fit.as_ref() == "page-width" { 140. } else { 80. };
                cx.notify();
            })),
    )
    .child(say!("sample_text.zoom_document.shown_at", zoom = format!("{:.0}", self.zoom)))
