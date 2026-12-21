v_flex()
    .gap_3()
    .child(Spinner::new("versions-loading").small().label("正在加载版本…"))
    .child(Spinner::new("upload-queued").xsmall().label("正在排队，前面还有 2 个"))
    .child(
        // A part of a page that loads by itself.
        h_flex()
            .h(rems(6.))
            .justify_center()
            .child(Spinner::new("page-loading").label("正在读取相册…")),
    )
