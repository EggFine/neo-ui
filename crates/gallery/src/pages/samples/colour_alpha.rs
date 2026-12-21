h_flex()
    .items_start()
    .gap_6()
    .child(div().w(rems(18.)).child(self.see_through.clone()))
    .child(
        v_flex()
            .gap_2()
            .child(
                div().size_12().rounded_full().bg(neo_look::picked(
                    self.see_through.read(cx).colour(),
                )
                .opacity(self.see_through_alpha)),
            )
            .child(format!("{:.0}%", self.see_through_alpha * 100.)),
    )
