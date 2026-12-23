v_flex()
    .w_full()
    .gap_2()
    .child({
        // The formula bar shares the grid's editing: one field, here or
        // over the cell.
        let edit = self.ledger.read(cx).edit();
        let (go_to, insert) = (self.ledger.clone(), self.ledger.clone());
        let gallery = cx.entity();
        neo_ui::grid::FormulaBar::new("ledger-bar", &edit)
            .names(Ledger::names())
            .on_go_to(move |name, _, cx| go_to.update(cx, |grid, cx| Ledger::go_to(grid, name, cx)))
            .on_insert_function(move |window, cx| {
                insert.update(cx, |grid, cx| grid.begin_edit(Some("=SUM(".into()), window, cx));
            })
            .expanded(self.ledger_bar_expanded)
            .on_expand_change(move |expanded, _, cx| {
                gallery.update(cx, |this, cx| {
                    this.ledger_bar_expanded = expanded;
                    cx.notify();
                })
            })
    })
    .child(div().w_full().h(rems(28.)).child(self.ledger.clone()))
    .child({
        let grid = self.ledger.read(cx);
        let picked = grid.selection();
        let mode = grid.edit().read(cx).mode();
        h_flex()
            .gap_4()
            .text_sm()
            .child(edit_mode(mode))
            .child(say!("sample_text.grid_sheet.selected", range = neo_ui::grid::a1_range(picked.bounds())))
            .child(say!("sample_text.grid_sheet.active", cell = neo_ui::grid::a1_cell(picked.active())))
            .child(say!("sample_text.grid_sheet.zoom", zoom = format!("{:.0}", grid.zoom() * 100.)))
            .child(grid.delegate().said.clone())
    })
