v_flex()
    .w(rems(26.))
    .gap_3()
    .child(
        Switch::new("rows-loading")
            .label(say!("sample_text.skeleton_rows.loading"))
            .checked(self.rows_loading)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.rows_loading = *on;
                cx.notify();
            })),
    )
    .map(|column| {
        if self.rows_loading {
            // As tall as the rows that take its place.
            let rows = (0..3).map(|_| {
                Skeleton::new().h_11().rounded(radius_lg(cx))
            });
            column.child(
                SkeletonGroup::new("albums-loading")
                    .accessibility_label(say!("sample_text.skeleton_rows.loading_albums"))
                    .gap_2()
                    .children(rows),
            )
        } else {
            let rows = [say!("sample_text.skeleton_rows.spring"), say!("sample_text.skeleton_rows.graduation"), say!("sample_text.skeleton_rows.cats")].map(|name| {
                h_flex()
                    .h_11()
                    .px_3()
                    .rounded(radius_lg(cx))
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(name)
            });
            column.child(v_flex().gap_2().children(rows))
        }
    })
