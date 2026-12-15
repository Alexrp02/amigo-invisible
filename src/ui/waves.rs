use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

use crate::ids::AssignmentToken;

const VIEW_WIDTH: f64 = 160.0;
const VIEW_HEIGHT: f64 = 100.0;
const MARGIN: f64 = 8.0;
const POINT_COUNT: u8 = 32;

/// Wave parameters and path builder for the animated outline of a player tile.
/// The parameters come from the player's token, so the shape is stable across
/// visits, and the same geometry is animated in the browser by `app.js`.
#[derive(Debug, Clone, Copy)]
pub struct TileWave {
    pub wave_count: u8,
    pub amplitude: f64,
    pub corner_radius: f64,
    pub phase: f64,
    pub secondary_phase: f64,
    pub speed: f64,
}

impl TileWave {
    pub fn for_token(token: &AssignmentToken) -> Self {
        Self::from_seed(seed_from_text(&token.to_string()))
    }

    pub fn from_seed(seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let direction = if rng.random_bool(0.5) { 1.0 } else { -1.0 };

        Self {
            wave_count: rng.random_range(4_u8..=6_u8),
            amplitude: rounded(rng.random_range(2.4_f64..3.8_f64)),
            corner_radius: rounded(rng.random_range(16.0_f64..24.0_f64)),
            phase: rounded(rng.random_range(0.0_f64..std::f64::consts::TAU)),
            secondary_phase: rounded(rng.random_range(0.0_f64..std::f64::consts::TAU)),
            speed: rounded((1.1 + rng.random_range(0.0_f64..0.7_f64)) * direction),
        }
    }

    pub fn path(&self, elapsed: f64) -> String {
        let points = self.outline(elapsed);
        let mut path = format!("M {:.1} {:.1}", points[0].x, points[0].y);

        for index in 0..points.len() {
            let previous = points[(index + points.len() - 1) % points.len()];
            let current = points[index];
            let next = points[(index + 1) % points.len()];
            let after_next = points[(index + 2) % points.len()];

            let control1_x = current.x + (next.x - previous.x) / 6.0;
            let control1_y = current.y + (next.y - previous.y) / 6.0;
            let control2_x = next.x - (after_next.x - current.x) / 6.0;
            let control2_y = next.y - (after_next.y - current.y) / 6.0;

            path.push_str(&format!(
                " C {:.1} {:.1} {:.1} {:.1} {:.1} {:.1}",
                control1_x, control1_y, control2_x, control2_y, next.x, next.y
            ));
        }
        path.push_str(" Z");
        path
    }

    fn outline(&self, elapsed: f64) -> Vec<Point> {
        let left = MARGIN;
        let right = VIEW_WIDTH - MARGIN;
        let top = MARGIN;
        let bottom = VIEW_HEIGHT - MARGIN;
        let radius = self.corner_radius;
        let top_length = right - left - 2.0 * radius;
        let side_length = bottom - top - 2.0 * radius;
        let corner_length = std::f64::consts::PI * radius / 2.0;
        let perimeter = 2.0 * top_length + 2.0 * side_length + 4.0 * corner_length;
        let wave_length = std::f64::consts::TAU * f64::from(self.wave_count) / perimeter;
        let travel = self.speed * elapsed;

        let top_right_arc_start = top_length;
        let right_start = top_right_arc_start + corner_length;
        let bottom_right_arc_start = right_start + side_length;
        let bottom_start = bottom_right_arc_start + corner_length;
        let bottom_left_arc_start = bottom_start + top_length;
        let left_start = bottom_left_arc_start + corner_length;
        let top_left_arc_start = left_start + side_length;

        let mut points = Vec::with_capacity(usize::from(POINT_COUNT));
        for index in 0..POINT_COUNT {
            let distance = perimeter * f64::from(index) / f64::from(POINT_COUNT);
            let (base, normal) = if distance < top_right_arc_start {
                (
                    Point::new(left + radius + distance, top),
                    Point::new(0.0, -1.0),
                )
            } else if distance < right_start {
                let angle =
                    -std::f64::consts::FRAC_PI_2 + (distance - top_right_arc_start) / radius;
                let normal = Point::new(angle.cos(), angle.sin());
                (
                    Point::new(
                        right - radius + radius * normal.x,
                        top + radius + radius * normal.y,
                    ),
                    normal,
                )
            } else if distance < bottom_right_arc_start {
                (
                    Point::new(right, top + radius + (distance - right_start)),
                    Point::new(1.0, 0.0),
                )
            } else if distance < bottom_start {
                let angle = (distance - bottom_right_arc_start) / radius;
                let normal = Point::new(angle.cos(), angle.sin());
                (
                    Point::new(
                        right - radius + radius * normal.x,
                        bottom - radius + radius * normal.y,
                    ),
                    normal,
                )
            } else if distance < bottom_left_arc_start {
                (
                    Point::new(right - radius - (distance - bottom_start), bottom),
                    Point::new(0.0, 1.0),
                )
            } else if distance < left_start {
                let angle =
                    std::f64::consts::FRAC_PI_2 + (distance - bottom_left_arc_start) / radius;
                let normal = Point::new(angle.cos(), angle.sin());
                (
                    Point::new(
                        left + radius + radius * normal.x,
                        bottom - radius + radius * normal.y,
                    ),
                    normal,
                )
            } else if distance < top_left_arc_start {
                (
                    Point::new(left, bottom - radius - (distance - left_start)),
                    Point::new(-1.0, 0.0),
                )
            } else {
                let angle = std::f64::consts::PI + (distance - top_left_arc_start) / radius;
                let normal = Point::new(angle.cos(), angle.sin());
                (
                    Point::new(
                        left + radius + radius * normal.x,
                        top + radius + radius * normal.y,
                    ),
                    normal,
                )
            };

            let wave_angle = wave_length * distance - travel + self.phase;
            let offset = self.amplitude
                * (wave_angle.sin() + 0.3 * (2.0 * wave_angle + self.secondary_phase).sin());

            points.push(Point::new(
                base.x + normal.x * offset,
                base.y + normal.y * offset,
            ));
        }
        points
    }
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

fn rounded(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

fn seed_from_text(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_is_a_closed_spline_with_one_curve_per_point() {
        let wave = TileWave::from_seed(42);
        let path = wave.path(0.0);
        assert!(path.starts_with("M "));
        assert!(path.ends_with(" Z"));
        assert_eq!(path.matches(" C ").count(), usize::from(POINT_COUNT));
        assert!(!path.contains("NaN"));
    }

    #[test]
    fn same_seed_repeats_the_shape_and_time_moves_it() {
        let first = TileWave::from_seed(7);
        let second = TileWave::from_seed(7);
        assert_eq!(first.path(0.0), second.path(0.0));
        assert_ne!(first.path(0.0), first.path(0.6));
    }

    #[test]
    fn different_seeds_produce_different_shapes() {
        let first = TileWave::from_seed(1);
        let second = TileWave::from_seed(2);
        assert_ne!(first.path(0.0), second.path(0.0));
    }

    #[test]
    fn token_shape_is_stable_across_calls() {
        let token = AssignmentToken::generate();
        let first = TileWave::for_token(&token);
        let second = TileWave::for_token(&token);
        assert_eq!(first.path(0.0), second.path(0.0));
    }
}
