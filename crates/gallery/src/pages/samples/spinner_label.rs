v_flex()
    .gap_3()
    .child(Spinner::new("versions-loading").small().label(say!("sample_text.spinner_label.versions")))
    .child(Spinner::new("upload-queued").xsmall().label(say!("sample_text.spinner_label.queued")))
    .child(
        // A part of a page that loads by itself.
        h_flex()
            .h(rems(6.))
            .justify_center()
            .child(Spinner::new("page-loading").label(say!("sample_text.spinner_label.album"))),
    )
