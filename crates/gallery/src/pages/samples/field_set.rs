field_set("连接")
    .child(
        fields()
            .child(field().label("地址").control(Input::new(&self.site)))
            .child(field().label("密码").control(Input::new(&self.password))),
    )
