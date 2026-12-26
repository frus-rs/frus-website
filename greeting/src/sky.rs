//! The night sky and its fireworks, drawn from the time alone.

use frus::{Color, Path, Point, Rect, Scene, Size};

use crate::SHOW;

/// From the ground to the burst.
const RISE: f32 = 0.9;
/// From the burst to the last spark.
const BLOOM: f32 = 2.4;
const SPARKS: u32 = 40;
/// The two wings of the frus mark, and white.
const COLORS: [&str; 7] = [
    "#FFB020", "#FF6A1A", "#E8352B", "#22D3EE", "#3B82F6", "#FFFFFF", "#F472B6",
];

/// One firework.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    /// When it opens, in the show's seconds.
    pub start: f32,
    /// Where it opens, as fractions of the sky.
    pub x: f32,
    pub y: f32,
    /// Its radius, as a fraction of the sky's smaller side.
    pub reach: f32,
    pub seed: u32,
}

impl Burst {
    /// One that opens at once, where the sky was pressed.
    pub fn pressed(now: f32, at: Point, sky: Size) -> Self {
        Self {
            start: now,
            x: at.x / sky.width.max(1.0),
            y: at.y / sky.height.max(1.0),
            reach: 0.32,
            seed: (at.x * 31.0 + at.y * 17.0) as u32,
        }
    }

    pub fn alive(&self, now: f32) -> bool {
        now >= self.start && now < self.start + BLOOM
    }
}

/// A number in `0..1`, always the same for the same two.
fn random(seed: u32, index: u32) -> f32 {
    let mut n = seed.wrapping_mul(0x9E37_79B9) ^ index.wrapping_mul(0x85EB_CA6B);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) & 0x00FF_FFFF) as f32 / 0x0100_0000 as f32
}

/// The show: one burst after another, then a finale. The last spark is out before it ends.
pub fn show() -> impl Iterator<Item = Burst> {
    let last = SHOW - BLOOM - 0.1;
    (0..64u32)
        .map(move |i| {
            // The finale's twenty bursts share its last five seconds.
            let start = if i < 44 {
                1.0 + i as f32 * (last - 6.0) / 44.0
            } else {
                last - 5.0 + (i - 44) as f32 * 0.25
            };
            Burst {
                start,
                x: 0.08 + 0.84 * random(i, 1),
                y: 0.1 + 0.42 * random(i, 2),
                reach: 0.2 + 0.18 * random(i, 3),
                seed: i,
            }
        })
        .filter(move |b| b.start <= last)
}

pub fn paint(scene: &mut Scene, area: Rect, now: f32, added: &[Burst]) {
    night(scene, area);
    stars(scene, area);
    for burst in show() {
        shell(scene, area, now, &burst);
        bloom(scene, area, now, &burst);
    }
    for burst in added {
        bloom(scene, area, now, burst);
    }
    hills(scene, area);
}

fn dot(scene: &mut Scene, at: Point, radius: f32, color: Color) {
    let side = radius * 2.0;
    scene.draw_rect(
        Rect::new(at.x - radius, at.y - radius, side, side),
        color,
        radius,
        0.0,
        color,
    );
}

fn night(scene: &mut Scene, area: Rect) {
    let top = Point::new(area.x, area.y);
    let bottom = Point::new(area.x, area.y + area.height);
    scene.fill_path_gradient(
        &Path::rect(area),
        Color::hex("#05070F"),
        Color::hex("#16213F"),
        top,
        bottom,
    );
}

fn stars(scene: &mut Scene, area: Rect) {
    for i in 0..90 {
        let at = Point::new(
            area.x + area.width * random(1000 + i, 1),
            area.y + area.height * 0.8 * random(1000 + i, 2),
        );
        let glow = 0.15 + 0.5 * random(1000 + i, 3);
        dot(
            scene,
            at,
            0.5 + random(1000 + i, 4),
            Color::WHITE.fade(glow),
        );
    }
}

/// The shell on its way up, with a short tail.
fn shell(scene: &mut Scene, area: Rect, now: f32, burst: &Burst) {
    let since = now - (burst.start - RISE);
    if !(0.0..RISE).contains(&since) {
        return;
    }
    let bottom = area.y + area.height;
    let top = area.y + area.height * burst.y;
    for tail in 0..6 {
        let t = ((since - tail as f32 * 0.025) / RISE).max(0.0);
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        let at = Point::new(
            area.x + area.width * burst.x,
            bottom + (top - bottom) * eased,
        );
        let glow = 0.8 * (1.0 - tail as f32 / 6.0);
        dot(scene, at, 1.6, Color::hex("#FFD2A8").fade(glow));
    }
}

/// Sparks flung out, slowed by the air, falling and fading.
fn bloom(scene: &mut Scene, area: Rect, now: f32, burst: &Burst) {
    if !burst.alive(now) {
        return;
    }
    let age = now - burst.start;
    let reach = burst.reach * area.width.min(area.height * 1.4);
    let center = Point::new(
        area.x + area.width * burst.x,
        area.y + area.height * burst.y,
    );
    let main = COLORS[burst.seed as usize % COLORS.len()];
    let second = COLORS[(burst.seed as usize / 2 + 3) % COLORS.len()];

    // The flash as it opens.
    let flash = (1.0 - age / 0.35).max(0.0);
    if flash > 0.0 {
        let radius = reach * 0.8;
        let color = Color::hex(main);
        scene.fill_path_radial(
            &Path::circle(center, radius),
            color.fade(0.35 * flash),
            color.fade(0.0),
            center,
            Size::new(radius, radius),
            0.0,
        );
    }

    for spark in 0..SPARKS {
        let angle =
            std::f32::consts::TAU * (spark as f32 + random(burst.seed, spark)) / SPARKS as f32;
        // The square root spreads the sparks evenly over the disc.
        let speed = 0.35 + 0.65 * random(burst.seed, 100 + spark).sqrt();
        let color = Color::hex(if spark % 3 == 0 { second } else { main });
        for tail in 0..4 {
            let t = age - tail as f32 * 0.045;
            if t < 0.0 {
                break;
            }
            let out = reach * speed * (1.0 - (-2.6 * t).exp());
            let fall = reach * 0.11 * t * t;
            let at = Point::new(
                center.x + angle.cos() * out,
                center.y + angle.sin() * out + fall,
            );
            let left = (1.0 - t / BLOOM).max(0.0);
            let size = (reach * 0.014).clamp(1.0, 2.6) * (0.5 + 0.5 * left);
            let glow = left.powf(1.4) * (1.0 - tail as f32 * 0.24);
            dot(scene, at, size, color.fade(glow));
        }
    }
}

fn hills(scene: &mut Scene, area: Rect) {
    let (w, h) = (area.width, area.height);
    let at = |x: f32, y: f32| Point::new(area.x + w * x, area.y + h * y);
    for (color, rise) in [("#0E1626", 0.0), ("#070B14", 0.06)] {
        let hill = Path::new()
            .move_to(at(0.0, 0.88 + rise))
            .cubic_to(
                at(0.2, 0.8 + rise),
                at(0.35, 0.95 + rise),
                at(0.55, 0.88 + rise),
            )
            .cubic_to(
                at(0.72, 0.82 + rise),
                at(0.85, 0.86 + rise),
                at(1.0, 0.9 + rise),
            )
            .line_to(at(1.0, 1.0))
            .line_to(at(0.0, 1.0))
            .close();
        scene.fill_path(&hill, Color::hex(color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_spark_is_out_before_the_show_ends() {
        assert!(show().count() > 40);
        for burst in show() {
            assert!(
                burst.start - RISE >= 0.0,
                "{burst:?} opens before its shell can rise"
            );
            assert!(!burst.alive(SHOW), "{burst:?} is cut short");
        }
    }

    #[test]
    fn a_pressed_burst_opens_where_and_when_it_was_pressed() {
        let burst = Burst::pressed(3.0, Point::new(50.0, 20.0), Size::new(200.0, 100.0));
        assert_eq!((burst.x, burst.y), (0.25, 0.2));
        assert!(burst.alive(3.0) && !burst.alive(3.0 + BLOOM));
    }

    #[test]
    fn the_sky_is_the_same_at_the_same_instant() {
        let draw = |now| {
            let mut scene = Scene::new();
            paint(&mut scene, Rect::new(0.0, 0.0, 800.0, 500.0), now, &[]);
            scene.len()
        };
        assert_eq!(draw(6.0), draw(6.0));
        // Bursts are up in the middle, and only the sky and the hills are left at the end.
        assert!(draw(6.0) > draw(SHOW));
        assert_eq!(draw(SHOW), 93);
    }
}
