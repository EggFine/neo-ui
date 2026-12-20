render_kpi_strip(
    vec![
        NeoKpiItem::new("cpu", "处理器", "23%")
            .subtext("8 核")
            .sparkline(SparklineProps::new(
                vec![12., 18., 15., 22., 30., 26., 23.],
                cx.theme().primary,
            )),
        NeoKpiItem::new("memory", "内存", "5.2 GB").subtext("共 16 GB"),
        NeoKpiItem::new("players", "在线", "12")
            .subtext("上限 20")
            .accent(cx.theme().success),
    ],
    cx,
)
