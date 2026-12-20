field_set("连接")
    .child(
        fields()
            .child(field().label("地址").child(Input::new(&self.site)))
            .child(field().label("密码").child(Input::new(&self.password))),
    )
