//! The view model of a zoomable image: what part of the image is shown,
//! at what zoom, and the one mapping between image and screen that
//! drawing, hit testing and the gestures use. The image viewport
//! (`egui_pop_viewport::view` re-exports it) and the library's comparison
//! share it, so a gesture changes the same [`View`] in each.
//!
//! - **Zoom is physical**: [`View::zoom`] counts physical screen pixels
//!   per image pixel, so 100 % is exactly `1.0` and means one image pixel
//!   on one pixel of the window's surface, whatever the window's scale.
//! - **Whole-pixel offsets**: [`Mapping`] snaps the image's origin to a
//!   whole physical pixel, so at 100 %, at whole zooms (200 %, 300 %) and
//!   at their inverses no column is repeated or skipped.
//! - **The ladder**: [`zoom_in`] and [`zoom_out`] walk [`ZOOM_LADDER`];
//!   the wheel ([`wheel_zoom`]) is continuous but stops at 100 % when it
//!   crosses it, so exact pixels are always one notch away.

use egui::{Pos2, Rect, Vec2, pos2};

use super::WHEEL_RATE;

/// The zoom steps of [`zoom_in`] and [`zoom_out`], in physical pixels
/// per image pixel: whole ratios first (100 % is `1.0`).
pub const ZOOM_LADDER: &[f64] = &[
    1.0 / 16.0,
    1.0 / 12.0,
    1.0 / 8.0,
    1.0 / 6.0,
    1.0 / 4.0,
    1.0 / 3.0,
    1.0 / 2.0,
    2.0 / 3.0,
    1.0,
    2.0,
    3.0,
    4.0,
    8.0,
    16.0,
    32.0,
];

/// The smallest zoom (a very large image fitted in a small view).
pub const MIN_ZOOM: f64 = 1.0 / 256.0;
/// The largest zoom.
pub const MAX_ZOOM: f64 = 64.0;

/// How the zoom is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zoom {
    /// The whole image in the view, centred; follows the view's size.
    Fit,
    /// Physical screen pixels per image pixel (100 % is `1.0`).
    Px(f64),
}

/// What is shown: a zoom and the image point at the centre of the view.
/// The application owns it (a window, a document); the viewport changes
/// it through gestures and says so with signals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub zoom: Zoom,
    /// The image point at the centre of the view, in image pixels
    /// (ignored while fitting).
    pub center: [f64; 2],
}

impl Default for View {
    fn default() -> Self {
        View::fit()
    }
}

impl View {
    /// The whole image, centred.
    pub fn fit() -> View {
        View {
            zoom: Zoom::Fit,
            center: [0.0, 0.0],
        }
    }

    /// 100 %: one image pixel per physical pixel, around `center`.
    pub fn actual(center: [f64; 2]) -> View {
        View {
            zoom: Zoom::Px(1.0),
            center,
        }
    }

    /// A zoom (clamped to [`MIN_ZOOM`]..[`MAX_ZOOM`]) around `center`.
    pub fn at(zoom: f64, center: [f64; 2]) -> View {
        View {
            zoom: Zoom::Px(zoom.clamp(MIN_ZOOM, MAX_ZOOM)),
            center,
        }
    }

    /// Whether the view follows the window (fit).
    pub fn is_fit(&self) -> bool {
        self.zoom == Zoom::Fit
    }

    /// The same view with fit resolved against a mapping (what is shown,
    /// as explicit numbers).
    pub fn resolved(&self, m: &Mapping) -> View {
        View::at(m.zoom, m.center)
    }
}

/// The zoom that shows a whole image in a view of `rect_px` physical
/// pixels.
pub fn fit_zoom(image: [f64; 2], rect_px: Vec2) -> f64 {
    if image[0] <= 0.0 || image[1] <= 0.0 {
        return 1.0;
    }
    (f64::from(rect_px.x) / image[0])
        .min(f64::from(rect_px.y) / image[1])
        .clamp(MIN_ZOOM, MAX_ZOOM)
}

const EPS: f64 = 1e-9;

/// The next ladder step above `zoom` (or [`MAX_ZOOM`]'s step).
pub fn zoom_in(zoom: f64) -> f64 {
    ZOOM_LADDER
        .iter()
        .copied()
        .find(|z| *z > zoom * (1.0 + EPS))
        .unwrap_or(ZOOM_LADDER[ZOOM_LADDER.len() - 1].max(zoom))
}

/// The next ladder step below `zoom` (or the smallest step).
pub fn zoom_out(zoom: f64) -> f64 {
    ZOOM_LADDER
        .iter()
        .rev()
        .copied()
        .find(|z| *z < zoom * (1.0 - EPS))
        .unwrap_or(ZOOM_LADDER[0].min(zoom))
}

/// The zoom after a wheel motion of `points` (positive zooms in): a
/// continuous factor that stops at exactly 100 % when it crosses it.
pub fn wheel_zoom(zoom: f64, points: f32) -> f64 {
    let next = (zoom * (f64::from(points) * WHEEL_RATE).exp()).clamp(MIN_ZOOM, MAX_ZOOM);
    let crosses = (zoom < 1.0 - EPS && next > 1.0) || (zoom > 1.0 + EPS && next < 1.0);
    if crosses { 1.0 } else { next }
}

/// The mapping between image pixels, physical pixels and points for one
/// frame of one viewport in one window. Build it with [`Mapping::new`];
/// every conversion of the viewport (drawing, tiles, hit tests, the
/// readout) goes through it.
///
/// Physical pixels are counted from the window's top left corner, as the
/// GPU draws them; a physical pixel `n` covers `n..n+1` and its centre is
/// `n + 0.5`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mapping {
    /// The viewport, in points.
    pub rect: Rect,
    /// Physical pixels per point of the window drawing it.
    pub ppp: f32,
    /// Physical pixels per image pixel (fit resolved).
    pub zoom: f64,
    /// Where image point `(0, 0)` lands, in physical pixels: whole
    /// numbers.
    pub origin: [f64; 2],
    /// The image point at the centre of the view.
    pub center: [f64; 2],
    /// The image's size in pixels.
    pub image: [f64; 2],
    /// The viewport in physical pixels, rounded: `[x0, y0, x1, y1]`.
    pub rect_px: [f64; 4],
}

impl Mapping {
    /// The mapping of a view of an image (`image`, its size in pixels)
    /// into `rect` (points) on a window with `ppp` physical pixels per
    /// point.
    pub fn new(view: &View, image: [f64; 2], rect: Rect, ppp: f32) -> Mapping {
        let p = f64::from(ppp);
        let rect_px = [
            (f64::from(rect.min.x) * p).round(),
            (f64::from(rect.min.y) * p).round(),
            (f64::from(rect.max.x) * p).round(),
            (f64::from(rect.max.y) * p).round(),
        ];
        let size = Vec2::new(
            (rect_px[2] - rect_px[0]) as f32,
            (rect_px[3] - rect_px[1]) as f32,
        );
        let (zoom, center) = match view.zoom {
            Zoom::Fit => (fit_zoom(image, size), [image[0] / 2.0, image[1] / 2.0]),
            Zoom::Px(z) => (z.clamp(MIN_ZOOM, MAX_ZOOM), view.center),
        };
        let mid = [
            (rect_px[0] + rect_px[2]) / 2.0,
            (rect_px[1] + rect_px[3]) / 2.0,
        ];
        let origin = [
            (mid[0] - center[0] * zoom).round(),
            (mid[1] - center[1] * zoom).round(),
        ];
        Mapping {
            rect,
            ppp,
            zoom,
            origin,
            center,
            image,
            rect_px,
        }
    }

    /// An image point in physical pixels.
    pub fn image_to_px(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.origin[0] + p[0] * self.zoom,
            self.origin[1] + p[1] * self.zoom,
        ]
    }

    /// A physical position in image pixels.
    pub fn px_to_image(&self, px: [f64; 2]) -> [f64; 2] {
        [
            (px[0] - self.origin[0]) / self.zoom,
            (px[1] - self.origin[1]) / self.zoom,
        ]
    }

    /// An image point on screen, in points.
    pub fn image_to_screen(&self, p: [f64; 2]) -> Pos2 {
        let px = self.image_to_px(p);
        let s = f64::from(self.ppp);
        pos2((px[0] / s) as f32, (px[1] / s) as f32)
    }

    /// A screen position (points) in image pixels, continuous.
    pub fn screen_to_image(&self, pos: Pos2) -> [f64; 2] {
        let s = f64::from(self.ppp);
        self.px_to_image([f64::from(pos.x) * s, f64::from(pos.y) * s])
    }

    /// A rectangle of the image (`[x0, y0, x1, y1]`, image pixels) on
    /// screen, in points.
    pub fn image_rect_to_screen(&self, r: [f64; 4]) -> Rect {
        Rect::from_min_max(
            self.image_to_screen([r[0], r[1]]),
            self.image_to_screen([r[2], r[3]]),
        )
    }

    /// The image pixel drawn on the physical pixel under `pos` (points),
    /// or `None` outside the image. This is the drawing's own rule: the
    /// physical pixel's centre, mapped to the image, floored. The pixel
    /// readout and the tests use it.
    pub fn pixel_at(&self, pos: Pos2) -> Option<[i64; 2]> {
        let s = f64::from(self.ppp);
        let n = [
            (f64::from(pos.x) * s).floor() + 0.5,
            (f64::from(pos.y) * s).floor() + 0.5,
        ];
        let p = self.px_to_image(n);
        let (x, y) = (p[0].floor(), p[1].floor());
        (x >= 0.0 && y >= 0.0 && x < self.image[0] && y < self.image[1])
            .then_some([x as i64, y as i64])
    }

    /// The part of the image in view, clipped to the image:
    /// `[x0, y0, x1, y1]` in image pixels, or `None` when nothing of it is
    /// visible.
    pub fn visible(&self) -> Option<[f64; 4]> {
        let a = self.px_to_image([self.rect_px[0], self.rect_px[1]]);
        let b = self.px_to_image([self.rect_px[2], self.rect_px[3]]);
        let r = [
            a[0].max(0.0),
            a[1].max(0.0),
            b[0].min(self.image[0]),
            b[1].min(self.image[1]),
        ];
        (r[2] > r[0] && r[3] > r[1]).then_some(r)
    }

    /// The view centred so that image point `at` stays under the screen
    /// position `pos` at another zoom (zooming around the pointer).
    pub fn zoom_around(&self, pos: Pos2, zoom: f64) -> View {
        let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        let s = f64::from(self.ppp);
        let at = self.screen_to_image(pos);
        let mid = [
            (self.rect_px[0] + self.rect_px[2]) / 2.0,
            (self.rect_px[1] + self.rect_px[3]) / 2.0,
        ];
        let offset = [f64::from(pos.x) * s - mid[0], f64::from(pos.y) * s - mid[1]];
        View::at(zoom, [at[0] - offset[0] / zoom, at[1] - offset[1] / zoom])
    }

    /// The view moved by a drag of `delta` points (the image follows the
    /// pointer).
    pub fn panned(&self, delta: Vec2) -> View {
        let s = f64::from(self.ppp);
        View::at(
            self.zoom,
            [
                self.center[0] - f64::from(delta.x) * s / self.zoom,
                self.center[1] - f64::from(delta.y) * s / self.zoom,
            ],
        )
    }
}
