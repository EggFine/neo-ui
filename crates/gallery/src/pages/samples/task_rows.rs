v_flex()
    .w_full()
    .child(render_neo_task_row(
        NeoTaskRowProps::new("download", NeoTaskStatus::Running, "下载资源包")
            .subtitle("assets.zip")
            .progress(Some(41.))
            .bytes_text("12.4 MB / 30 MB")
            .speed_text("2.1 MB/s")
            .eta_text("8 秒"),
        cx,
    ))
    .child(render_neo_task_row(
        NeoTaskRowProps::new("verify", NeoTaskStatus::Completed, "校验文件")
            .subtitle("1,204 个文件"),
        cx,
    ))
    .child(render_neo_task_row(
        NeoTaskRowProps::new("upload", NeoTaskStatus::Failed, "上传备份")
            .error_text("服务器拒绝了连接"),
        cx,
    ))
