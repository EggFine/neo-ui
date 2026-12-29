{
    let fold = self.demo_fold.sync(self.demo_folded, Instant::now(), neo_look::motion(cx));
    if fold.is_animating() {
        window.request_animation_frame();
    }
    h_flex()
        .items_start()
        .gap_4()
        .child(
            v_flex()
                .w(fold.width())
                .p_1()
                .gap_1()
                .overflow_hidden()
                .rounded(radius_lg(cx))
                .bg(cx.theme().sidebar)
                .children([(IconName::House, say!("sample_text.sidebar_fold.home")), (IconName::Search, say!("sample_text.sidebar_fold.search")), (IconName::Settings, say!("sample_text.sidebar_fold.settings"))].map(
                    |(icon, label)| {
                        h_flex()
                            .h(rems(2.))
                            .px_2()
                            .gap_2()
                            .child(Icon::new(icon).size(rems(1.)))
                            .child(div().opacity(fold.text_opacity()).child(label))
                    },
                )),
        )
        .child(
            Button::new("fold-demo")
                .outline()
                .small()
                .label(if self.demo_folded { say!("sample_text.sidebar_fold.expand") } else { say!("sample_text.sidebar_fold.collapse") })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.demo_folded = !this.demo_folded;
                    cx.notify();
                })),
        )
}
