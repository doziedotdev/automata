//! Mouse movement curves.
//!
//! A move is a list of waypoints `(ms offset, point)`. `Human` bends the path through a
//! cubic Bézier with randomised control points and eases in and out, which reads as a
//! hand on a mouse rather than a robot drawing a ruler line.

use crate::model::{Curve, Point};

/// Waypoint spacing. 4 ms is 250 Hz: smooth on high-refresh displays, cheap to send.
pub const STEP_MS: u32 = 4;

fn ease_in_out(t: f64) -> f64 {
    // Smootherstep: zero velocity and acceleration at both ends.
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn bezier(p0: (f64, f64), p1: (f64, f64), p2: (f64, f64), p3: (f64, f64), t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

/// Waypoints from `from` to `to` over `duration_ms`, always ending exactly on `to`.
/// `rng` supplies values in `0.0..1.0` (injected so tests are deterministic).
pub fn waypoints(from: Point, to: Point, duration_ms: u32, curve: Curve, mut rng: impl FnMut() -> f64) -> Vec<(u32, Point)> {
    if curve == Curve::Instant || duration_ms < STEP_MS || from == to {
        return vec![(duration_ms, to)];
    }
    let p0 = (from.x as f64, from.y as f64);
    let p3 = (to.x as f64, to.y as f64);
    let (dx, dy) = (p3.0 - p0.0, p3.1 - p0.1);
    let len = (dx * dx + dy * dy).sqrt();
    let (p1, p2) = if curve == Curve::Human {
        // Perpendicular unit vector; bend both control points to the same side, by a
        // random 4-16% of the distance, so the path arcs gently like a wrist movement.
        let (nx, ny) = (-dy / len, dx / len);
        let side = if rng() < 0.5 { -1.0 } else { 1.0 };
        let b1 = side * len * (0.04 + rng() * 0.12);
        let b2 = side * len * (0.02 + rng() * 0.08);
        (
            (p0.0 + dx * 0.3 + nx * b1, p0.1 + dy * 0.3 + ny * b1),
            (p0.0 + dx * 0.75 + nx * b2, p0.1 + dy * 0.75 + ny * b2),
        )
    } else {
        ((p0.0 + dx / 3.0, p0.1 + dy / 3.0), (p0.0 + dx * 2.0 / 3.0, p0.1 + dy * 2.0 / 3.0))
    };

    let steps = (duration_ms / STEP_MS).max(1);
    let mut out = Vec::with_capacity(steps as usize);
    let mut last = from;
    for i in 1..=steps {
        let linear = i as f64 / steps as f64;
        let t = if curve == Curve::Linear { linear } else { ease_in_out(linear) };
        let (x, y) = bezier(p0, p1, p2, p3, t);
        let p = Point { x: x.round() as i32, y: y.round() as i32 };
        let at = (duration_ms as u64 * i as u64 / steps as u64) as u32;
        if p != last || i == steps {
            out.push((at, p));
            last = p;
        }
    }
    if let Some(end) = out.last_mut() {
        end.1 = to;
    }
    out
}

/// Split integer motion `(dx, dy)` across waypoints without losing pixels to rounding.
pub fn relative_deltas(points: &[(u32, Point)], origin: Point) -> Vec<(u32, i32, i32)> {
    let mut prev = origin;
    points
        .iter()
        .map(|(at, p)| {
            let d = (*at, p.x - prev.x, p.y - prev.y);
            prev = *p;
            d
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq() -> impl FnMut() -> f64 {
        let mut n = 0.0;
        move || {
            n = (n + 0.37) % 1.0;
            n
        }
    }

    #[test]
    fn every_curve_ends_exactly_on_target() {
        let from = Point { x: 10, y: 20 };
        let to = Point { x: 913, y: -140 };
        for curve in [Curve::Instant, Curve::Linear, Curve::Ease, Curve::Human] {
            let w = waypoints(from, to, 300, curve, seq());
            assert_eq!(w.last().unwrap(), &(300, to), "{curve:?}");
            assert!(w.windows(2).all(|p| p[0].0 <= p[1].0), "time goes forward");
        }
    }

    #[test]
    fn ease_starts_slowly() {
        let w = waypoints(Point { x: 0, y: 0 }, Point { x: 1000, y: 0 }, 400, Curve::Ease, seq());
        let first_quarter = w.iter().find(|(t, _)| *t >= 100).unwrap().1.x;
        assert!(first_quarter < 250, "eased motion covers less than linear early on: {first_quarter}");
    }

    #[test]
    fn human_paths_bend_but_stay_near_the_line() {
        let w = waypoints(Point { x: 0, y: 0 }, Point { x: 1000, y: 0 }, 500, Curve::Human, seq());
        let max_dev = w.iter().map(|(_, p)| p.y.abs()).max().unwrap();
        assert!(max_dev > 5, "it bends");
        assert!(max_dev < 200, "but not wildly: {max_dev}");
    }

    #[test]
    fn relative_deltas_sum_to_the_full_move() {
        let from = Point { x: 0, y: 0 };
        let to = Point { x: 333, y: -77 };
        let w = waypoints(from, to, 250, Curve::Human, seq());
        let d = relative_deltas(&w, from);
        assert_eq!(d.iter().map(|x| x.1).sum::<i32>(), 333);
        assert_eq!(d.iter().map(|x| x.2).sum::<i32>(), -77);
    }
}
