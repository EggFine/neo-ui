Segmented::new("motion-level")
    .trough()
    .child("完整")
    .child("减少")
    .child("关闭")
    .selected_index(match neo_look::chosen(cx).motion() {
        Motion::Full => 0,
        Motion::Reduced => 1,
        Motion::Off => 2,
    })
    .on_click(|ix: &usize, _, cx| {
        let motion = [Motion::Full, Motion::Reduced, Motion::Off][*ix];
        neo_look::choose(neo_look::chosen(cx).with_motion(motion), cx);
    })
