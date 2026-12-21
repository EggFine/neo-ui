v_flex()
    .w(rems(18.))
    .gap_2()
    .child(
        Slider::new("volume", self.volume)
            .accessibility_label("音量")
            .on_change(cx.listener(|this, volume: &f32, _, cx| {
                this.volume = *volume;
                cx.notify();
            })),
    )
    .child(format!("音量 {:.0}", self.volume))
