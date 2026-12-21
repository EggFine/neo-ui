v_flex()
    .w_full()
    .gap_2()
    .child(div().w_full().h(rems(28.)).child(self.ledger.clone()))
    .child({
        let grid = self.ledger.read(cx);
        let picked = grid.selection();
        h_flex()
            .gap_4()
            .text_sm()
            .child(format!("选中 {}", neo_ui::grid::a1_range(picked.bounds())))
            .child(format!("活动单元格 {}", neo_ui::grid::a1_cell(picked.active())))
            .child(format!("缩放 {:.0}%", grid.zoom() * 100.))
            .child(grid.delegate().said.clone())
    })
