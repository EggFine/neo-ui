{
    let view = cx.weak_entity();
    let sort = self.menu_sort;
    let orders = ["名称", "修改日期", "大小"];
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
        .child(format!("在这里点右键：按{}排列", orders[sort]))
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
            menu.label("排列方式")
                .item(order(0))
                .item(order(1))
                .item(order(2))
                .separator()
                .submenu("新建", |menu, _, _| menu.item("文件夹").item("文本文档"))
                .item(MenuItem::new("刷新").icon(IconName::RefreshCw))
        })
}
