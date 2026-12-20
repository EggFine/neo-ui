v_flex()
    .gap_2()
    .child(div().text_size(HEADING).font_semibold().child("HEADING 标题"))
    .child(div().text_size(BODY).child("BODY 正文：界面上大多数文字的大小。"))
    .child(
        div()
            .text_size(CAPTION)
            .text_color(cx.theme().muted_foreground)
            .child("CAPTION 说明：数量、第二行、注释。"),
    )
