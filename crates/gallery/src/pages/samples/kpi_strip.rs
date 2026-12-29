KpiStrip::new(vec![
    Kpi::new("cpu", say!("sample_text.kpi_strip.cpu"), "23%")
        .subtext(say!("sample_text.kpi_strip.cores"))
        .sparkline(Sparkline::new(
            "cpu-trend",
            vec![12., 18., 15., 22., 30., 26., 23.],
            cx.theme().primary,
        )),
    Kpi::new("memory", say!("sample_text.kpi_strip.memory"), "5.2 GB").subtext(say!("sample_text.kpi_strip.memory_total")),
    Kpi::new("players", say!("sample_text.kpi_strip.online"), "12")
        .subtext(say!("sample_text.kpi_strip.limit"))
        .accent(cx.theme().success),
])
