h_flex()
    .items_start()
    .gap_4()
    .child(div().w(rems(13.)).h(rems(26.)).child(self.deck.clone()))
    .child({
        let deck = self.deck.read(cx);
        let (chosen, current) = deck.selection();
        v_flex()
            .gap_1()
            .child(say!("sample_text.thumbnails_slides.selected", count = chosen.len()))
            .children(current.map(|key| say!("sample_text.thumbnails_slides.current", key = key)))
    })
