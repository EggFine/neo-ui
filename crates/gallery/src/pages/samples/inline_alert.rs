InlineErrorAlert::new("save-failed")
    .title("保存失败")
    .detail("磁盘空间不足，腾出空间后再试一次。")
    .retrying(self.retrying)
    .on_retry(cx.listener(|this, _, _, cx| {
        this.retrying = true;
        this.after(Duration::from_millis(1200), cx, |this, _| {
            this.retrying = false;
        });
    }))
