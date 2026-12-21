field_set("连接")
    .child(
        fields()
            .child(field().label("地址").child(Input::new(&self.site).accessibility_label("地址")))
            .child(field().label("密码").child(Input::new(&self.password).accessibility_label("密码"))),
    )
