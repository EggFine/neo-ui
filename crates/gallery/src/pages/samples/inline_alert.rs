InlineErrorAlert::new("save-failed")
    .title(say!("sample_text.inline_alert.title"))
    .detail(say!("sample_text.inline_alert.detail"))
    .retrying(self.retrying)
    .on_retry(cx.listener(|this, _, _, cx| {
        this.retrying = true;
        this.after(Duration::from_millis(1200), cx, |this, _| {
            this.retrying = false;
        });
    }))
