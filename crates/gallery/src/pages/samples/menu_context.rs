{
    let view = cx.weak_entity();
    let sort = self.menu_sort;
    let orders = [say!("sample_text.menu_context.name"), say!("sample_text.menu_context.modified"), say!("sample_text.menu_context.size")];
    div()
        .id("files-area")
        .h(rems(6.))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(cx.theme().border)
        .text_color(cx.theme().muted_foreground)
        .child(say!("sample_text.menu_context.area", order = orders[sort]))
        .context_menu(move |menu, _, _| {
            let order = |place: usize| {
                let view = view.clone();
                MenuItem::new(orders[place])
                    .checked(place == sort)
                    .on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.menu_sort = place;
                            cx.notify();
                        })
                        .ok();
                    })
            };
            menu.label(say!("sample_text.menu_context.sort_by"))
                .item(order(0))
                .item(order(1))
                .item(order(2))
                .separator()
                .submenu(say!("sample_text.menu_context.new"), |menu, _, _| menu.item(say!("sample_text.menu_context.folder")).item(say!("sample_text.menu_context.text_file")))
                .item(MenuItem::new(say!("sample_text.menu_context.refresh")).icon(IconName::RefreshCw))
        })
}
