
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
}
