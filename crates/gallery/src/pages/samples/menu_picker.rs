{
    let view = cx.weak_entity();
    let picked = self.menu_view;
    let layouts = [say!("sample_text.menu_picker.list"), say!("sample_text.menu_picker.grid"), say!("sample_text.menu_picker.cards")];
    menu_picker("layout-picker", layouts[picked], cx)
        .w(rems(12.))
        .dropdown_menu(move |menu, _, _| {
            let menu = menu.check_side(Side::Right).min_w(rems(12.));
            layouts.into_iter().enumerate().fold(menu, |menu, (place, layout)| {
                let view = view.clone();
                menu.item(MenuItem::new(layout).checked(place == picked).on_click(
                    move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.menu_view = place;
                            cx.notify();
                        })
                        .ok();
                    },
                ))
            })
        })
}
