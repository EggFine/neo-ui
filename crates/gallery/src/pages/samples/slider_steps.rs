v_flex()
    .w(rems(18.))
    .gap_2()
    .child(
        Slider::new("brightness", self.brightness)
            .step(25.)
            .accessibility_label(say!("sample_text.slider_steps.brightness"))
            .on_change(cx.listener(|this, brightness: &f32, _, cx| {
                this.brightness = *brightness;
                cx.notify();
            })),
    )
