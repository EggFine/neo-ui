h_flex()
    .items_center()
    .gap_6()
    .child(
        ColourSwatches::new("tab-colours", neo_look::standard_colours(), 5)
            .accessibility_label(say!("sample_text.colour_swatches.tab_colour"))
            .selected(self.swatch)
            .on_pick({
                let view = cx.weak_entity();
                move |colour, _, cx| {
                    view.update(cx, |this, cx| {
                        this.swatch = Some(colour);
                        cx.notify();
                    })
                    .ok();
                }
            }),
    )
    .child(self.swatch.map(|colour| colour.text().to_uppercase()).unwrap_or_default())
