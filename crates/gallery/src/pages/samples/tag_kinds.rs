h_flex()
    .flex_wrap()
    .gap_2()
    .child(Tag::primary().child(say!("sample_text.tag_kinds.recommended")))
    .child(Tag::secondary().child(say!("sample_text.tag_kinds.beta")))
    .child(Tag::warning().child(say!("sample_text.tag_kinds.expiring")))
    .child(Tag::danger().child(say!("sample_text.tag_kinds.disabled")))
    .child(Tag::outline().child(say!("sample_text.tag_kinds.experimental")))
    // A filter that can be taken off: the app puts its × in.
    .child(
        Tag::chip().pr_0p5().child(say!("sample_text.tag_kinds.filter")).child(
            Button::new("chip-remove")
                .ghost()
                .compact()
                .size(rems(1.))
                .icon(IconName::X)
                .tooltip(say!("sample_text.tag_kinds.remove"))
                .on_click(|_, window, cx| {
                    Toast::info(say!("sample_text.tag_kinds.removed")).show(window, cx)
                }),
        ),
    )
