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
        .child(format!("在这里点右键，菜单开在按下的那一点：{said}"))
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
                        menu.item(MenuItem::new("剪切").on_click(did("剪切")))
                            .item(MenuItem::new("复制").on_click(did("复制")))
                            .item(MenuItem::new("粘贴").on_click(did("粘贴")))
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
