
#[cfg(test)]
use super::*;

#[cfg(test)]
mod hover_tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn line_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        LineChart::new(
            "traffic",
            ["Mon", "Tue", "Wed"],
            [Series::new("Visits", [10.0, 30.0, 20.0]), Series::new("Signups", [5.0, 15.0, 10.0])],
        )
        .height(200.0)
        .build(&t)
    }

    fn bar_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        BarChart::new(
            "revenue",
            ["Q1", "Q2", "Q3", "Q4"],
            [Series::new("New", [42.0, 58.0, 64.0, 81.0]), Series::new("Renewals", [30.0, 36.0, 41.0, 48.0])],
        )
        .height(200.0)
        .build(&t)
    }

    fn step(rt: &mut Runtime<()>, t: &mut f64, n: usize) {
        for _ in 0..n {
            *t += 1.0 / 60.0;
            rt.frame(*t);
        }
    }

    #[test]
    fn nice_range_centers_constant_series_and_charts_handle_edge_data() {
        let (lo, hi) = nice_range(5.0, 5.0);
        assert!(lo < 5.0 && hi > 5.0);
        assert!(((lo + hi) * 0.5 - 5.0).abs() < 1e-9, "constant series sits centred: {lo}..{hi}");
        assert_eq!(nice_range(f64::NAN, 1.0), (0.0, 1.0));
        let swapped = nice_range(10.0, 2.0);
        assert!(swapped.0 < swapped.1);

        let t = Theme::dark();
        let _ = Heatmap::new("h", ["r"], ["c"], vec![vec![5.0, 5.0]]).build(&t);
        let _ = PieChart::new("p", Vec::<Slice>::new()).build(&t);
        let _ = BarChart::new("b", ["A", "B"], [Series::new("s", [-4.0, 2.0])]).build(&t);
        let _ = Sparkline::new([1.0, f64::NAN, 3.0]).key("s").build(&t);
    }

    #[test]
    fn line_chart_hover_shows_crosshair_markers_and_tooltip() {
        let mut rt = Runtime::new((), line_view, (400.0, 260.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let canvas = rt.presented("traffic-canvas").expect("canvas").0;
        let x = canvas[0] + canvas[2] * 0.5;
        let y = canvas[1] + canvas[3] * 0.5;
        rt.pointer_move(x, y);
        step(&mut rt, &mut t, 6);
        let (cross, cross_op) = rt.presented("traffic-crosshair").expect("crosshair");
        assert!(cross_op > 0.9, "crosshair shows on hover: {cross_op}");
        let expect_x = canvas[0] + 10.0 + (canvas[2] - 20.0) * 0.5;
        assert!((cross[0] + cross[2] * 0.5 - expect_x).abs() < 2.0, "crosshair sits on the middle category: {cross:?}");
        let (tip, tip_op) = rt.presented("traffic-tip-1").expect("tooltip");
        assert!(tip_op > 0.9, "tooltip for the hovered category shows: {tip_op}");
        assert!(tip[2] > 100.0 && tip[3] > 40.0, "tooltip has a card rect: {tip:?}");
        let (_, other) = rt.presented("traffic-tip-0").expect("tooltip 0");
        assert!(other < 0.05, "other tooltips stay hidden: {other}");
        let (marker, marker_op) = rt.presented("traffic-marker-0").expect("marker");
        assert!(marker_op > 0.9, "series marker shows at the hovered point: {marker_op}");
        assert!(marker[1] >= canvas[1] + 5.0 && marker[1] <= canvas[1] + canvas[3], "marker lies in the plot: {marker:?}");

        rt.pointer_move(canvas[0] + canvas[2] - 12.0, y);
        step(&mut rt, &mut t, 2);
        let (_, tip_last) = rt.presented("traffic-tip-2").expect("tooltip 2");
        assert!(tip_last > 0.9, "the last category's tooltip shows near the right edge: {tip_last}");
        let (tip_rect, tip_prev) = rt.presented("traffic-tip-1").expect("tooltip 1");
        assert!(tip_prev < 0.05, "the previous tooltip hides: {tip_prev}");
        let last_rect = rt.presented("traffic-tip-2").expect("tooltip 2").0;
        assert!(last_rect[0] + last_rect[2] <= canvas[0] + canvas[2], "the last tooltip stays inside the chart: {last_rect:?}");
        let _ = tip_rect;

        rt.pointer_move(390.0, 250.0);
        step(&mut rt, &mut t, 2);
        assert!(rt.presented("traffic-crosshair").expect("crosshair").1 < 0.05, "crosshair hides on leave");
        assert!(rt.presented("traffic-tip-2").expect("tooltip 2").1 < 0.05, "tooltip hides on leave");
        assert!(rt.presented("traffic-marker-0").expect("marker 0").1 < 0.05, "markers hide on leave");
    }

    #[test]
    fn bar_chart_hover_highlights_the_band_and_shows_a_tooltip() {
        let mut rt = Runtime::new((), bar_view, (400.0, 260.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let canvas = rt.presented("revenue-canvas").expect("canvas").0;
        let band = (canvas[2] - 20.0) / 4.0;
        rt.pointer_move(canvas[0] + 10.0 + band * 1.5, canvas[1] + canvas[3] * 0.5);
        step(&mut rt, &mut t, 6);
        let (band_rect, band_op) = rt.presented("revenue-band").expect("band");
        assert!(band_op > 0.9, "hover band shows: {band_op}");
        assert!((band_rect[0] - (canvas[0] + 10.0 + band)).abs() < 1.0, "band covers the Q2 column: {band_rect:?}");
        assert!((band_rect[2] - band).abs() < 1.0, "band width matches the category: {band_rect:?}");
        let (_, tip_op) = rt.presented("revenue-tip-1").expect("tooltip");
        assert!(tip_op > 0.9, "Q2 tooltip shows: {tip_op}");
        let (_, other) = rt.presented("revenue-tip-0").expect("tooltip 0");
        assert!(other < 0.05, "other tooltips stay hidden: {other}");
        rt.pointer_move(390.0, 250.0);
        step(&mut rt, &mut t, 2);
        let (_, gone) = rt.presented("revenue-band").expect("band");
        assert!(gone < 0.05, "band hides when the pointer leaves: {gone}");
    }

    fn pie_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        el().key("root").size(240.0, 220.0).padding(12.0).child(
            PieChart::new("pie", [Slice::new("A", 50.0), Slice::new("B", 50.0)]).size(160.0).legend(false).build(&t),
        )
    }

    fn scatter_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        el().key("root").size(320.0, 240.0).padding(12.0).child(
            ScatterChart::new("sc", [(0.0, 0.0), (10.0, 10.0)]).height(180.0).build(&t),
        )
    }

    fn radar_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        el().key("root").size(240.0, 280.0).padding(12.0).child(
            RadarChart::new("rd", ["A", "B", "C"], [Series::new("S", [1.0, 0.5, 0.25])]).max(1.0).size(180.0).legend(false).build(&t),
        )
    }

    fn heatmap_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        el().key("root").size(280.0, 200.0).padding(12.0).child(
            Heatmap::new("hm", ["R1", "R2"], ["C1", "C2"], vec![vec![1.0, 2.0], vec![3.0, 4.0]]).cell(36.0).build(&t),
        )
    }

    fn spark_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        el().key("root").size(180.0, 80.0).padding(12.0).child(
            Sparkline::new([1.0, 3.0, 2.0, 4.0]).size(120.0, 32.0).key("sp").build(&t),
        )
    }

    fn zoom_line_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        el().key("root").size(360.0, 260.0).padding(12.0).child(
            LineChart::new("zl", ["M", "T", "W", "Th"], [Series::new("s", [1.0, 2.0, 3.0, 4.0])])
                .zoom(2.0)
                .pan(1.0)
                .height(200.0)
                .legend(false)
                .build(&t),
        )
    }

    fn zoom_bar_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::dark();
        el().key("root").size(360.0, 260.0).padding(12.0).child(
            BarChart::new("zb", ["M", "T", "W", "Th"], [Series::new("s", [1.0, 2.0, 3.0, 4.0])])
                .zoom(2.0)
                .pan(0.0)
                .height(200.0)
                .legend(false)
                .build(&t),
        )
    }

    #[test]
    fn pie_scatter_radar_and_heatmap_show_hover_tips() {
        let mut rt = Runtime::new((), pie_view, (240.0, 220.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let pie = rt.presented("pie-pie").expect("pie").0;
        rt.pointer_move(pie[0] + pie[2] * 0.75, pie[1] + pie[3] * 0.5);
        step(&mut rt, &mut t, 6);
        assert!(rt.presented("pie-tip-0").expect("pie tip 0").1 > 0.9, "right half hovers the first slice");
        rt.pointer_move(pie[0] + pie[2] * 0.25, pie[1] + pie[3] * 0.5);
        step(&mut rt, &mut t, 3);
        assert!(rt.presented("pie-tip-1").expect("pie tip 1").1 > 0.9, "left half hovers the second slice");
        assert!(rt.presented("pie-tip-0").expect("pie tip 0").1 < 0.05, "previous slice tip hides");
        rt.pointer_move(235.0, 210.0);
        step(&mut rt, &mut t, 2);
        assert!(rt.presented("pie-tip-1").expect("pie tip 1").1 < 0.05, "pie tip hides on leave");

        let mut rt = Runtime::new((), scatter_view, (320.0, 240.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let canvas = rt.presented("sc-canvas").expect("scatter canvas").0;
        rt.pointer_move(canvas[0] + 10.0, canvas[1] + canvas[3] - 10.0);
        step(&mut rt, &mut t, 6);
        assert!(rt.presented("sc-tip-0").expect("scatter tip").1 > 0.9, "nearest point tip shows");
        assert!(rt.presented("sc-marker").expect("scatter marker").1 > 0.9, "nearest point marker shows");
        rt.pointer_move(canvas[0] + canvas[2] * 0.5, canvas[1] + canvas[3] * 0.5);
        step(&mut rt, &mut t, 3);
        assert!(rt.presented("sc-marker").expect("scatter marker").1 < 0.05, "marker hides away from points");

        let mut rt = Runtime::new((), radar_view, (240.0, 280.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let radar = rt.presented("rd-radar").expect("radar").0;
        rt.pointer_move(radar[0] + radar[2] * 0.5, radar[1] + 14.0);
        step(&mut rt, &mut t, 6);
        assert!(rt.presented("rd-tip-0").expect("radar tip").1 > 0.9, "first radar vertex tip shows");
        assert!(rt.presented("rd-marker").expect("radar marker").1 > 0.9, "radar vertex marker shows");
        rt.pointer_move(radar[0] + radar[2] * 0.5, radar[1] + radar[3] * 0.5);
        step(&mut rt, &mut t, 3);
        assert!(rt.presented("rd-marker").expect("radar marker").1 < 0.05, "radar marker hides at centre");

        let mut rt = Runtime::new((), heatmap_view, (280.0, 200.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let cell = rt.presented("hm-cell-1-1").expect("heatmap cell").0;
        rt.pointer_move(cell[0] + cell[2] * 0.5, cell[1] + cell[3] * 0.5);
        step(&mut rt, &mut t, 6);
        assert!(rt.presented("hm-tip-3").expect("heatmap tip").1 > 0.9, "hovered cell tip shows");
        rt.pointer_move(275.0, 195.0);
        step(&mut rt, &mut t, 2);
        assert!(rt.presented("hm-tip-3").expect("heatmap tip").1 < 0.05, "heatmap tip hides on leave");
    }

    #[test]
    fn sparkline_hover_shows_marker_and_value_tip() {
        let mut rt = Runtime::new((), spark_view, (180.0, 80.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let sp = rt.presented("sp").expect("sparkline").0;
        rt.pointer_move(sp[0] + sp[2] * (2.0 / 3.0), sp[1] + sp[3] * 0.5);
        step(&mut rt, &mut t, 6);
        assert!(rt.presented("sp-tip-2").expect("spark tip").1 > 0.9, "nearest index tip shows");
        assert!(rt.presented("sp-dot").expect("spark dot").1 > 0.9, "sparkline dot shows");
        rt.pointer_move(175.0, 75.0);
        step(&mut rt, &mut t, 2);
        assert!(rt.presented("sp-dot").expect("spark dot").1 < 0.05, "sparkline dot hides on leave");
        assert!(rt.presented("sp-tip-2").expect("spark tip").1 < 0.05, "sparkline tip hides on leave");
    }

    #[test]
    fn zoom_and_pan_window_line_and_bar_categories() {
        assert_eq!(data_window(4, 2.0, 1.0), (2, 2));
        assert_eq!(data_window(5, 2.0, 0.0), (0, 3));
        assert_eq!(data_window(4, 99.0, 1.0), (3, 1));
        assert_eq!(data_window(4, f32::NAN, 2.0), (0, 4));
        assert_eq!(data_window(1, 2.0, 0.5), (0, 1));

        let mut rt = Runtime::new((), zoom_line_view, (360.0, 260.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let canvas = rt.presented("zl-canvas").expect("line canvas").0;
        rt.pointer_move(canvas[0] + canvas[2] - 12.0, canvas[1] + canvas[3] * 0.5);
        step(&mut rt, &mut t, 6);
        assert!(rt.presented("zl-tip-1").expect("zoomed line tip").1 > 0.9, "last windowed category is tip 1");
        assert!(rt.presented("zl-tip-2").is_none(), "hidden categories do not render tooltip cards");

        let mut rt = Runtime::new((), zoom_bar_view, (360.0, 260.0), Env::new(true, 1.0));
        rt.check_live_only(false);
        rt.frame(0.0);
        let mut t = 0.0;
        step(&mut rt, &mut t, 1);
        let canvas = rt.presented("zb-canvas").expect("bar canvas").0;
        let band = (canvas[2] - 20.0) / 2.0;
        rt.pointer_move(canvas[0] + 10.0 + band * 0.5, canvas[1] + canvas[3] * 0.5);
        step(&mut rt, &mut t, 6);
        assert!(rt.presented("zb-tip-0").expect("zoomed bar tip").1 > 0.9, "first windowed bar is tip 0");
        assert!(rt.presented("zb-tip-2").is_none(), "hidden bar categories do not render tooltip cards");
    }
}
