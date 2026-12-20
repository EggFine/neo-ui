div().w(rems(16.)).child(render_sparkline(
    "traffic",
    SparklineProps::new(
        vec![3., 5., 4., 8., 6., 9., 12., 10., 14., 11.],
        cx.theme().primary,
    )
    .height(px(48.))
    .fill_alpha(0.18),
))
