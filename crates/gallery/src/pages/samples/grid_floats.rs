v_flex()
    .w_full()
    .gap_2()
    .child({
        // A press on the cells, not on an item (which takes its own), lets
        // the picked item go.
        let board = self.board.downgrade();
        div()
            .w_full()
            .h(rems(24.))
            .capture_any_mouse_down(move |_, _, cx| Board::pick(&board, None, cx))
            .child(self.board.clone())
    })
    .child(
        div()
            .text_sm()
            .child(self.board.read(cx).delegate().said()),
    )
