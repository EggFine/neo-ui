{
    let said = self.point_said.clone();
    div()
        .id("point-area")
        .h(rems(6.))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(cx.theme().border)
        .text_color(cx.theme().muted_foreground)
        .child(say!("sample_text.menu_at_point.area", said = said))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                let view = cx.weak_entity();
                let did = move |what: &'static str| {
                    let view = view.clone();
                    move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                        view.update(cx, |this, cx| {
                            this.point_said = what.into();
                            cx.notify();
                        })
                        .ok();
                    }
                };
                this.point_menu = Some(PointMenu::open(
                    event.position,
                    window,
                    cx,
                    move |menu, _, _| {
                        menu.item(MenuItem::new(say!("sample_text.menu_at_point.cut")).on_click(did(say!("sample_text.menu_at_point.cut"))))
                            .item(MenuItem::new(say!("sample_text.menu_at_point.copy")).on_click(did(say!("sample_text.menu_at_point.copy"))))
                            .item(MenuItem::new(say!("sample_text.menu_at_point.paste")).on_click(did(say!("sample_text.menu_at_point.paste"))))
                    },
                    |this, _, cx| {
                        this.point_menu = None;
                        cx.notify();
                    },
                ));
                cx.notify();
            }),
        )
        .children(self.point_menu.as_ref().map(PointMenu::render))
}
