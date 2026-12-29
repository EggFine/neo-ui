v_flex()
    .w_full()
    .child(
        TaskRow::new("download", TaskStatus::Running, say!("sample_text.task_rows.download"))
            .subtitle("assets.zip")
            .progress(Some(41.))
            .bytes_text("12.4 MB / 30 MB")
            .speed_text("2.1 MB/s")
            .eta_text(say!("sample_text.task_rows.eta")),
    )
    .child(
        TaskRow::new("verify", TaskStatus::Completed, say!("sample_text.task_rows.verify"))
            .subtitle(say!("sample_text.task_rows.files")),
    )
    .child(
        TaskRow::new("upload", TaskStatus::Failed, say!("sample_text.task_rows.upload"))
            .error_text(say!("sample_text.task_rows.refused")),
    )
