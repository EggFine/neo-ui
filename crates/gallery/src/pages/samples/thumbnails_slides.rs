h_flex()
    .items_start()
    .gap_4()
    .child(div().w(rems(13.)).h(rems(26.)).child(self.deck.clone()))
    .child({
        let deck = self.deck.read(cx);
        let (chosen, current) = deck.selection();
        v_flex()
            .gap_1()
            .child(format!("选中 {} 张", chosen.len()))
            .children(current.map(|key| format!("当前：第 {key} 号幻灯片")))
    })
