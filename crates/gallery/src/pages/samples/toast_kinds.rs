// Pushed onto the window: they show at its top right.
h_flex()
    .flex_wrap()
    .gap_2()
    .child(
        Button::new("toast-success")
            .label("成功")
            .on_click(|_, window, cx| {
                window.push_notification(Toast::success("设置已保存"), cx);
            }),
    )
    .child(
        Button::new("toast-info")
            .label("提示")
            .on_click(|_, window, cx| {
                window.push_notification(Toast::info("有 3 个文件可以更新"), cx);
            }),
    )
    .child(
        Button::new("toast-warning")
            .label("警告")
            .on_click(|_, window, cx| {
                window.push_notification(Toast::warning("有 1 个文件没能复制"), cx);
            }),
    )
    .child(
        Button::new("toast-error")
            .label("失败")
            .on_click(|_, window, cx| {
                let toast = Toast::error("磁盘空间不足，清理后再试一次。")
                    .title("没能导出");
                window.push_notification(toast, cx);
            }),
    )
