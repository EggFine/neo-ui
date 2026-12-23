v_flex()
    .w(rems(18.))
    .gap_2()
    .child(
        Slider::new("volume", self.volume)
            .accessibility_label(say!("sample_text.slider_basic.volume"))
            .on_change(cx.listener(|this, volume: &f32, _, cx| {
                this.volume = *volume;
                cx.notify();
            })),
    )
    .child(say!("sample_text.slider_basic.volume_is", volume = format!("{:.0}", self.volume)))
