//! The view model: what part of the image is shown, at what zoom, and the
//! one mapping between image and screen that drawing, hit testing and the
//! pixel readout all use.
//!
//! <div class="warning">Experimental: may change in any release
//! (docs/stability.md).</div>
//!
//! - **Zoom is physical**: [`View::zoom`] counts physical screen pixels
//!   per image pixel, so 100 % is exactly `1.0` and means one image pixel
//!   on one pixel of the window's surface, whatever the window's scale.
//!   Each window converts with its own `pixels_per_point`, so the same
//!   view shown in two windows is 1:1 in both.
//! - **Whole-pixel offsets**: [`Mapping`] snaps the image's origin to a
//!   whole physical pixel, so at 100 %, at whole zooms (200 %, 300 %) and
//!   at their inverses no column is repeated or skipped.
//! - **The ladder**: [`zoom_in`] and [`zoom_out`] walk [`ZOOM_LADDER`];
//!   the wheel ([`wheel_zoom`]) is continuous but stops at 100 % when it
//!   crosses it, so exact pixels are always one notch away.
//!
//! ```
//! use egui_pop_viewport::view::{Mapping, View};
//!
//! let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(400.0, 300.0));
//! // 100 % on a window at 150 %: one image pixel per physical pixel.
//! let view = View::actual([500.0, 400.0]);
//! let m = Mapping::new(&view, [1000.0, 800.0], rect, 1.5);
//! assert_eq!(m.zoom, 1.0);
//! let p = m.image_to_screen([500.0, 400.0]);
//! assert_eq!(m.pixel_at(p), Some([500, 400]));
//! ```
//!
//! The model lives in `egui_pop_core::pointer::view`, shared with every
//! zoomable image view (the library's comparison), so a gesture changes
//! the same [`View`] in each.

pub use egui_pop_core::pointer::view::{
    MAX_ZOOM, MIN_ZOOM, Mapping, View, WHEEL_RATE, ZOOM_LADDER, Zoom, fit_zoom, wheel_zoom,
    zoom_in, zoom_out,
};

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Rect, Vec2, pos2};

    const SCALES: [f32; 5] = [1.0, 1.25, 1.5, 1.75, 2.0];

    fn rect() -> Rect {
        Rect::from_min_size(pos2(13.0, 7.0), Vec2::new(301.0, 203.0))
    }

    #[test]
    fn hundred_percent_maps_each_physical_column_to_one_image_column() {
        for ppp in SCALES {
            for center in [[100.0, 80.0], [100.5, 80.25], [100.37, 79.91]] {
                let m = Mapping::new(&View::actual(center), [400.0, 300.0], rect(), ppp);
                assert_eq!(m.zoom, 1.0);
                assert_eq!(m.origin, [m.origin[0].round(), m.origin[1].round()]);
                let mut last = None;
                for n in (m.rect_px[0] as i64)..(m.rect_px[2] as i64) {
                    let pos = pos2(((n as f64 + 0.5) / f64::from(ppp)) as f32, 100.0);
                    let Some([x, _]) = m.pixel_at(pos) else {
                        continue;
                    };
                    if let Some(l) = last {
                        assert_eq!(x, l + 1, "ppp {ppp}, column {n}");
                    }
                    last = Some(x);
                }
                assert!(last.is_some());
            }
        }
    }

    #[test]
    fn whole_zooms_repeat_each_image_column_exactly_n_times() {
        for ppp in SCALES {
            for zoom in [2.0, 3.0, 4.0] {
                let m = Mapping::new(&View::at(zoom, [50.3, 40.7]), [400.0, 300.0], rect(), ppp);
                let mut runs: Vec<(i64, u32)> = Vec::new();
                for n in (m.rect_px[0] as i64)..(m.rect_px[2] as i64) {
                    let pos = pos2(((n as f64 + 0.5) / f64::from(ppp)) as f32, 100.0);
                    let Some([x, _]) = m.pixel_at(pos) else {
                        continue;
                    };
                    match runs.last_mut() {
                        Some((l, c)) if *l == x => *c += 1,
                        _ => runs.push((x, 1)),
                    }
                }
                // The first and last runs may be cut by the view's edges.
                for (_, c) in &runs[1..runs.len() - 1] {
                    assert_eq!(f64::from(*c), zoom, "ppp {ppp}");
                }
            }
        }
    }

    #[test]
    fn image_and_screen_round_trip() {
        for ppp in SCALES {
            let m = Mapping::new(&View::at(0.37, [123.0, 45.0]), [800.0, 600.0], rect(), ppp);
            let p = [321.25, 456.5];
            let back = m.screen_to_image(m.image_to_screen(p));
            assert!((back[0] - p[0]).abs() < 1e-3 && (back[1] - p[1]).abs() < 1e-3);
        }
    }

    #[test]
    fn fit_shows_the_whole_image_centred() {
        let m = Mapping::new(&View::fit(), [1000.0, 500.0], rect(), 2.0);
        assert!((m.zoom - 602.0 / 1000.0).abs() < 1e-9);
        let v = m.visible().unwrap();
        assert_eq!(v, [0.0, 0.0, 1000.0, 500.0]);
    }

    #[test]
    fn the_ladder_walks_whole_ratios_and_the_wheel_stops_at_100() {
        assert_eq!(zoom_in(1.0), 2.0);
        assert_eq!(zoom_out(1.0), 2.0 / 3.0);
        assert_eq!(zoom_in(0.9), 1.0);
        assert_eq!(zoom_out(1.1), 1.0);
        assert_eq!(zoom_in(32.0), 32.0);
        assert_eq!(zoom_out(1.0 / 16.0), 1.0 / 16.0);
        // Crossing 100 % stops on it, from either side.
        assert_eq!(wheel_zoom(0.9, 200.0), 1.0);
        assert_eq!(wheel_zoom(1.2, -200.0), 1.0);
        // From 100 %, the wheel leaves it.
        assert!(wheel_zoom(1.0, 50.0) > 1.0);
        assert!(wheel_zoom(1.0, -50.0) < 1.0);
    }

    #[test]
    fn zooming_around_a_point_keeps_it_under_the_pointer() {
        for ppp in SCALES {
            let m = Mapping::new(&View::at(0.5, [200.0, 150.0]), [400.0, 300.0], rect(), ppp);
            let pos = pos2(100.0, 60.0);
            let at = m.screen_to_image(pos);
            let v = m.zoom_around(pos, 2.0);
            let m2 = Mapping::new(&v, [400.0, 300.0], rect(), ppp);
            let back = m2.screen_to_image(pos);
            // Within the origin's snap of half a physical pixel.
            assert!((back[0] - at[0]).abs() <= 0.5 / 2.0 + 1e-9);
            assert!((back[1] - at[1]).abs() <= 0.5 / 2.0 + 1e-9);
        }
    }
}
