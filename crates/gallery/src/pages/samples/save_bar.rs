// The bar floats at the bottom of the nearest relative container.
v_flex()
    .relative()
    .w_full()
    .h(rems(9.))
    .child(
        Switch::new("dirty")
            .label(say!("sample_text.save_bar.dirty"))
            .checked(self.dirty)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.dirty = *on;
                cx.notify();
            })),
    )
    .child(
        SaveBar::new("save-bar")
            .dirty(self.dirty)
            .saving(self.saving)
            .just_saved(self.just_saved)
            .on_save(cx.listener(|this, _, _, cx| {
                this.saving = true;
                this.after(Duration::from_millis(900), cx, |this, cx| {
                    this.saving = false;
                    this.dirty = false;
                    this.just_saved = true;
                    this.after(FEEDBACK_DEBOUNCE, cx, |this, _| {
                        this.just_saved = false;
                    });
                });
            }))
            .on_discard(cx.listener(|this, _, _, cx| {
                this.dirty = false;
                cx.notify();
            })),
    )
