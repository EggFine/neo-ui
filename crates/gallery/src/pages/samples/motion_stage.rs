v_flex()
    .items_start()
    .gap_3()
    .child(
        Button::new("next-card")
            .outline()
            .small()
            .icon(IconName::RefreshCw)
            .label(say!("sample_text.motion_stage.next"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.card += 1;
                cx.notify();
            })),
    )
    .child(
        // A new key replays the entrance: a fade and 10px of travel.
        MotionStage::new("card-stage", format!("card-{}", self.card))
            .direction(MotionDirection::Vertical)
            .distance(px(10.))
            .duration(SLOW)
            .child(
                v_flex()
                    .w(rems(16.))
                    .p_4()
                    .gap_1()
                    .rounded(radius_lg(cx))
                    .bg(cx.theme().muted)
                    .child(div().font_semibold().child(say!("sample_text.motion_stage.card", number = self.card + 1)))
                    .child(div().text_sm().child(say!("sample_text.motion_stage.note"))),
            ),
    )
