// Markdown that is written already: release notes, a message in a history.
Markdown::new(
    "release-notes",
    r#"## 0.3 版本

这一版的重点是**启动更快**，还有几处小改动：

- 冷启动快了一倍
- 表格可以按列排序
- 修好了暗色下 `Select` 的边框

| 平台 | 状态 |
| --- | --- |
| Windows | 已发布 |
| macOS | 测试中 |

升级前先读一遍[迁移指南](https://neo-ui.dev/upgrade)。

~~~rust
let reply = cx.new(MarkdownState::new);
reply.update(cx, |reply, cx| reply.push("你好", cx));
~~~
"#,
)
// A link does only this: here, say where it would go.
.on_link_click(|url, window, cx| {
    Toast::info(format!("会打开 {url}")).show(window, cx);
})
