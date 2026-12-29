ErrorState::new(say!("sample_text.error_state.title"))
    .detail(say!("sample_text.error_state.detail"))
    .retrying(self.retrying)
    .on_retry(
        "retry",
        cx.listener(|this, _, _, cx| {
            this.retrying = true;
            this.after(Duration::from_millis(1200), cx, |this, _| {
                this.retrying = false;
            });
        }),
    )
