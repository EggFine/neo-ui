ErrorState::new("加载失败")
    .detail("连接超时，请检查网络后重试。")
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
