h_flex()
    .gap_4()
    .items_center()
    .child(
        ZoomControl::new("zoom-slides", self.slide_zoom)
            .range(10., 400.)
            .slider_shown(self.slide_zoom_slider)
            .fit_button("fit-slide", "使幻灯片适应当前窗口")
            .on_change(cx.listener(|this, percent: &f32, _, cx| {
                this.slide_zoom = *percent;
                cx.notify();
            }))
            .on_fit(cx.listener(|this, _: &SharedString, _, cx| {
                this.slide_zoom = 66.;
                cx.notify();
            })),
    )
    .child(
        Switch::new("zoom-slider-shown")
            .label("显示滑块")
            .checked(self.slide_zoom_slider)
            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                this.slide_zoom_slider = *checked;
                cx.notify();
            })),
    )
