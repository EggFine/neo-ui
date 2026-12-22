h_flex()
    .flex_wrap()
    .gap_2()
    .child(Tag::primary().child("推荐"))
    .child(Tag::secondary().child("测试版"))
    .child(Tag::warning().child("即将过期"))
    .child(Tag::danger().child("已停用"))
    .child(Tag::outline().child("实验"))
    // A filter that can be taken off: the app puts its × in.
    .child(
        Tag::chip().pr_0p5().child("筛选条件").child(
            Button::new("chip-remove")
                .ghost()
                .compact()
                .size(rems(1.))
                .icon(IconName::X)
                .tooltip("移除筛选条件")
                .on_click(|_, window, cx| {
                    Toast::info("移除：应用在这里去掉这个筛选条件").show(window, cx)
                }),
        ),
    )
