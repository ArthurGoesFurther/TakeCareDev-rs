//! The intro's pixel art. `frame` draws the picture at time `t` (seconds) into a 192×120 canvas;
//! captions and buttons are added on top by the window. Everything is drawn in code, like the face.
use crate::exercises::{Brows, Lids, Mouth, Pose};
use crate::sprite::{OUTLINE, Raster, Rgba, SKIN, draw_face};
use std::sync::OnceLock;

pub const W: i32 = 192;
pub const H: i32 = 120;

// ---------- timeline ----------

/// The office scene ends here; a wipe reveals the statistics scene over `WIPE` seconds.
pub const A_END: f32 = 12.0;
pub const WIPE: f32 = 0.6;
const GRID_AT: f32 = A_END + WIPE;
const WAVE_2020: (f32, f32) = (16.5, 4.0); // start, duration: 34 of 100 get glasses
const WAVE_2050: (f32, f32) = (22.5, 3.5); // 16 more
const YEAR_FLIP: f32 = 22.0;
const GRID_OUT: f32 = 28.0;
pub const CTA_AT: f32 = 29.5;
const SHARE_2020: usize = 34;
const SHARE_2050: usize = 50;

/// (start, text key): the caption that is on screen from `start` until the next entry.
pub const PHASES: [(f32, &str); 8] = [
    (0.0, "intro.a1"),
    (3.0, "intro.a2"),
    (6.0, "intro.a3"),
    (9.0, "intro.a4"),
    (GRID_AT, "intro.e1"),
    (16.0, "intro.e2"),
    (YEAR_FLIP, "intro.e3"),
    (GRID_OUT, "intro.e4"),
];

pub fn caption(t: f32) -> (&'static str, f32) {
    let (start, key) = PHASES.iter().rev().find(|(s, _)| t >= *s).copied().unwrap_or(PHASES[0]);
    (key, start)
}

/// Whether the "out of 100" label belongs on screen.
pub fn show_share_label(t: f32) -> bool {
    (WAVE_2020.0..GRID_OUT).contains(&t)
}

// ---------- colors ----------

const fn rgb(c: u32) -> Rgba {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}
const WHITE: Rgba = rgb(0xffffff);
const LIGHT: Rgba = rgb(0xfff3bd);
const SHADE: Rgba = rgb(0xf0aa3c);
const MOUTH: Rgba = rgb(0xb8325a);
const ACCENT: Rgba = rgb(0x7b6cf6);
const LAVENDER: Rgba = rgb(0xb7acff);
const GLASSES: Rgba = rgb(0x6a55e8);
const WALL_DAY: Rgba = rgb(0xffefcf);
const WALL_NIGHT: Rgba = rgb(0x4b3d72);
const SKY_DAY: Rgba = rgb(0x9fd8f5);
const SKY_NIGHT: Rgba = rgb(0x1f1840);
const WOOD: Rgba = rgb(0xb9825a);
const WOOD_DARK: Rgba = rgb(0x8f5f3f);
const SILVER: Rgba = rgb(0xcfd3e0);
const SILVER_DARK: Rgba = rgb(0x9aa0b4);
const CHAIR: Rgba = rgb(0x5c4a86);
const CUP: Rgba = rgb(0xfffdf6);
const COFFEE: Rgba = rgb(0x6b3f2a);
const POT: Rgba = rgb(0xd46a4f);
const LEAF: Rgba = rgb(0x5fbf6b);
const LEAF_DRY: Rgba = rgb(0x9a8a4a);
const BAGS: Rgba = rgb(0xc9879f);
const RED_EYES: Rgba = rgb(0xff6f7a);
const BG_STATS: Rgba = rgb(0x2b2140);
const CLOCK_BG: Rgba = rgb(0x2a1f3d);

fn mix(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [f(0), f(1), f(2), 255]
}

// ---------- drawing helpers ----------

/// A raster plus a clip edge: pixels at or right of `clip_x` are dropped (used by the wipe).
pub struct Canvas<'a> {
    pub r: &'a mut Raster,
    clip_x: i32,
}

impl<'a> Canvas<'a> {
    pub fn new(r: &'a mut Raster) -> Self {
        Self { r, clip_x: i32::MAX }
    }
    fn put(&mut self, x: i32, y: i32, c: Rgba) {
        if x < self.clip_x {
            self.r.put(x, y, c);
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c);
            }
        }
    }
    fn disc(&mut self, cx: i32, cy: i32, radius: f32, c: Rgba) {
        let r = radius.ceil() as i32;
        for dy in -r..=r {
            for dx in -r..=r {
                if ((dx * dx + dy * dy) as f32) <= radius * radius {
                    self.put(cx + dx, cy + dy, c);
                }
            }
        }
    }
    /// A filled box with a 1 px outline and cut corners.
    fn rrect(&mut self, x: i32, y: i32, w: i32, h: i32, fill: Rgba) {
        for yy in 0..h {
            for xx in 0..w {
                let (right, bottom) = (xx == w - 1, yy == h - 1);
                if (xx == 0 || right) && (yy == 0 || bottom) {
                    continue;
                }
                let edge = xx == 0 || yy == 0 || right || bottom;
                self.put(x + xx, y + yy, if edge { OUTLINE } else { fill });
            }
        }
    }
}

const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b001, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

fn advance(ch: char, scale: i32) -> i32 {
    (if ch == ':' { 2 } else { 4 }) * scale
}

fn text_width(s: &str, scale: i32) -> i32 {
    s.chars().map(|ch| advance(ch, scale)).sum::<i32>() - scale
}

/// Digits and colons in a 3×5 pixel font.
fn text(c: &mut Canvas, x: i32, y: i32, s: &str, scale: i32, col: Rgba) {
    let mut cx = x;
    for ch in s.chars() {
        if ch == ':' {
            c.rect(cx, y + scale, scale, scale, col);
            c.rect(cx, y + 3 * scale, scale, scale, col);
        } else if let Some(d) = ch.to_digit(10) {
            for (row, bits) in DIGITS[d as usize].iter().enumerate() {
                for column in 0..3 {
                    if bits >> (2 - column) & 1 == 1 {
                        c.rect(cx + column * scale, y + row as i32 * scale, scale, scale, col);
                    }
                }
            }
        }
        cx += advance(ch, scale);
    }
}

/// The big face with a tired look: `red` turns the whites pink, `bags` adds dark circles.
fn face(c: &mut Canvas, x: i32, y: i32, pose: &Pose, red: f32, bags: i32) {
    let tint = mix(WHITE, RED_EYES, red);
    draw_face(&mut |px, py, col| c.put(px, py, if col == WHITE { tint } else { col }), pose, x, y);
    for row in 0..bags {
        let (from, to) = if row == 0 { (4, 8) } else { (5, 7) };
        for dx in from..=to {
            c.put(x + dx, y + 14 + row, BAGS);
            c.put(x + dx + 11, y + 14 + row, BAGS);
        }
    }
}

// ---------- scene 1: the office ----------

const STARS: [(i32, i32); 7] = [(18, 18), (26, 30), (47, 20), (50, 44), (20, 46), (41, 50), (30, 22)];

fn scene_office(c: &mut Canvas, t: f32) {
    let d = (t / 11.0).clamp(0.0, 1.0); // 0 = morning, 1 = late night
    let dusk = ((d - 0.5) / 0.4).clamp(0.0, 1.0);
    c.rect(0, 0, W, H, mix(WALL_DAY, WALL_NIGHT, ((d - 0.55) / 0.4).clamp(0.0, 1.0)));

    // Window with a sun that sets and a moon that rises.
    let sky = mix(SKY_DAY, SKY_NIGHT, dusk);
    c.rect(12, 12, 44, 44, OUTLINE);
    c.rect(14, 14, 40, 40, sky);
    if d < 0.75 {
        c.disc(24 + (d * 30.0) as i32, 26 + (d * d * 40.0) as i32, 5.0, SKIN);
    }
    if dusk > 0.2 {
        c.disc(42, 26, 5.0, LIGHT);
        c.disc(45, 24, 4.5, sky);
        for (i, &(x, y)) in STARS.iter().enumerate() {
            if dusk > 0.45 && (t * 2.0 + i as f32 * 1.7).sin() > -0.3 {
                c.put(x, y, WHITE);
            }
        }
    }
    c.rect(33, 14, 2, 40, OUTLINE);
    c.rect(14, 33, 40, 2, OUTLINE);
    c.rect(10, 56, 48, 3, OUTLINE);
    c.rect(11, 56, 46, 2, WOOD);

    // Wall clock: the day flies by.
    let hours = 9.0 + d * 14.0;
    let clock = format!("{}:{:02}", hours as i32, (hours.fract() * 60.0) as i32);
    c.rect(130, 12, 48, 18, OUTLINE);
    c.rect(132, 14, 44, 14, CLOCK_BG);
    text(c, 154 - text_width(&clock, 2) / 2, 16, &clock, 2, LIGHT);

    // Chair back, shoulders and face.
    let beat = ((t / 3.0) as usize).min(3);
    c.rrect(74, 62, 44, 32, CHAIR);
    c.rrect(78, 76, 36, 16, ACCENT);
    let asleep = t >= 11.0;
    let blink_every = [2.0, 3.6, 6.0, 1.0e9][beat];
    let blinking = t > 0.8 && t % blink_every < 0.12;
    let (lids, mouth, brows) = match beat {
        0 | 1 => (Lids::Open, Mouth::Smile, Brows::None),
        _ if asleep => (Lids::Relaxed, Mouth::O, Brows::None),
        _ => (Lids::Half, Mouth::Tense, Brows::Tense),
    };
    let pose = Pose { look_y: 0.5, lids: if blinking && !asleep { Lids::Closed } else { lids }, mouth, brows, ..Pose::default() };
    let bob = (beat <= 1 && (t * 9.0).sin() > 0.6) as i32; // typing nods
    face(c, 83, 55 + bob, &pose, [0.0, 0.1, 0.25, 0.45][beat], [0, 0, 1, 2][beat]);
    if asleep {
        const Z: [u8; 4] = [0b1111, 0b0010, 0b0100, 0b1111];
        for (i, &(x, rise)) in [(113, 0.0f32), (121, 0.5)].iter().enumerate() {
            let y = 64 - ((t * 7.0 + rise * 14.0) % 18.0) as i32;
            let s = 1 + i as i32;
            for (row, bits) in Z.iter().enumerate() {
                for column in 0..4 {
                    if bits >> (3 - column) & 1 == 1 {
                        c.rect(x + column * s, y + row as i32 * s, s, s, WHITE);
                    }
                }
            }
        }
    }

    // Desk, laptop (we see its back), coffee cups and a plant that is not doing great.
    c.rect(0, 88, W, 5, WOOD);
    c.rect(0, 88, W, 1, LIGHT);
    c.rect(0, 93, W, H - 93, WOOD_DARK);
    c.rect(20, 99, 58, 16, WOOD);
    c.rect(21, 100, 56, 14, WOOD_DARK);
    c.rect(46, 105, 6, 2, LIGHT);
    c.rect(114, 99, 58, 16, WOOD);
    c.rect(115, 100, 56, 14, WOOD_DARK);
    c.rect(140, 105, 6, 2, LIGHT);
    c.rect(62, 88, 68, 3, SILVER_DARK);
    c.rrect(66, 77, 60, 12, SILVER);
    c.disc(96, 83, 2.0, mix(SILVER, WHITE, 0.8));

    for i in 0..beat {
        let age = t - 3.0 * (i + 1) as f32;
        let drop = if age < 0.2 { ((1.0 - age / 0.2) * 12.0) as i32 } else { 0 };
        let x = 140 + 13 * i as i32;
        c.rrect(x, 81 - drop, 8, 7, CUP);
        c.rect(x + 1, 82 - drop, 6, 2, COFFEE);
        c.rect(x + 8, 83 - drop, 2, 3, OUTLINE);
        c.put(x + 9, 84 - drop, CUP);
        if drop == 0 {
            let sway = ((t * 3.0 + i as f32).sin() > 0.0) as i32;
            c.put(x + 3 + sway, 78, WHITE);
            c.put(x + 4 - sway, 76, WHITE);
        }
    }
    let wilt = beat as f32 / 3.0;
    c.rrect(21, 82, 12, 7, POT);
    for (i, h) in [9, 12, 8].iter().enumerate() {
        let h = (*h as f32 * (1.0 - 0.45 * wilt)) as i32;
        c.rect(23 + 4 * i as i32, 82 - h, 2, h, mix(LEAF, LEAF_DRY, wilt));
    }
}

// ---------- scene 2: every third ----------

const STAT_STARS: [(i32, i32); 14] =
    [(6, 8), (30, 4), (60, 6), (96, 3), (126, 9), (150, 5), (180, 10), (4, 60), (122, 90), (150, 108), (184, 70), (8, 108), (176, 112), (100, 108)];

/// Each of the 100 faces gets a random rank; the lowest ranks are the ones who get glasses first.
fn ranks() -> &'static [usize; 100] {
    static RANKS: OnceLock<[usize; 100]> = OnceLock::new();
    RANKS.get_or_init(|| {
        let mut keys: Vec<(u32, usize)> = (0..100usize)
            .map(|i| {
                let mut x = (i as u32 + 1).wrapping_mul(0x9e37_79b1);
                x ^= x >> 15;
                x = x.wrapping_mul(0x85eb_ca6b);
                x ^= x >> 13;
                (x, i)
            })
            .collect();
        keys.sort();
        let mut out = [0; 100];
        for (rank, (_, idx)) in keys.iter().enumerate() {
            out[*idx] = rank;
        }
        out
    })
}

fn glass_time(rank: usize) -> f32 {
    if rank < SHARE_2020 {
        WAVE_2020.0 + rank as f32 * WAVE_2020.1 / SHARE_2020 as f32
    } else {
        WAVE_2050.0 + (rank - SHARE_2020) as f32 * WAVE_2050.1 / (SHARE_2050 - SHARE_2020) as f32
    }
}

fn glasses_count(t: f32) -> usize {
    let first = ((t - WAVE_2020.0) / WAVE_2020.1 * SHARE_2020 as f32).clamp(0.0, SHARE_2020 as f32) as usize;
    if t < WAVE_2050.0 {
        return first;
    }
    SHARE_2020 + ((t - WAVE_2050.0) / WAVE_2050.1 * (SHARE_2050 - SHARE_2020) as f32).clamp(0.0, (SHARE_2050 - SHARE_2020) as f32) as usize
}

const ROW_WIDTHS: [i32; 8] = [5, 7, 9, 9, 9, 9, 7, 5];

/// A 9×8 person; `k` dims it into the background, `ring` is the glasses' color.
fn tiny_face(c: &mut Canvas, x: i32, y: i32, glasses: Option<Rgba>, k: f32) {
    let m = |col: Rgba| mix(BG_STATS, col, k);
    for (row, &w) in ROW_WIDTHS.iter().enumerate() {
        let x0 = (9 - w) / 2;
        for dx in 0..w {
            c.put(x + x0 + dx, y + row as i32, m(if row >= 6 { SHADE } else { SKIN }));
        }
    }
    for ex in [2, 6] {
        c.put(x + ex, y + 3, m(OUTLINE));
    }
    for (mx, my) in [(3, 5), (4, 6), (5, 5)] {
        c.put(x + mx, y + my, m(MOUTH));
    }
    if let Some(ring) = glasses {
        for ex in [2, 6] {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx != 0 || dy != 0 {
                        c.put(x + ex + dx, y + 3 + dy, m(ring));
                    }
                }
            }
        }
        c.put(x + 4, y + 3, m(ring));
    }
}

fn scene_stats(c: &mut Canvas, t: f32) {
    c.rect(0, 0, W, H, BG_STATS);
    for (i, &(x, y)) in STAT_STARS.iter().enumerate() {
        let on = (t * 2.0 + i as f32 * 1.7).sin() > 0.2;
        c.put(x, y, mix(BG_STATS, WHITE, if on { 0.9 } else { 0.35 }));
    }

    let ranks = ranks();
    let n = glasses_count(t);
    let k = 1.0 - ((t - GRID_OUT) / 0.8).clamp(0.0, 1.0);
    if k > 0.0 {
        for idx in 0..100usize {
            let born = GRID_AT + idx as f32 * 0.03;
            if t < born {
                continue;
            }
            let (i, j) = ((idx % 10) as i32, (idx / 10) as i32);
            let hop = if t - born < 0.1 { -1 } else { 0 };
            let rank = ranks[idx];
            let ring = (rank < n).then(|| if t - glass_time(rank) < 0.18 { WHITE } else { GLASSES });
            tiny_face(c, 16 + i * 10, 12 + j * 9 + hop, ring, k);
        }
        // Right side: the year and how many of the hundred wear glasses.
        if t >= WAVE_2020.0 {
            let year = 2020 + 10 * (((t - YEAR_FLIP) / 0.15) as i32).clamp(0, 3);
            text(c, 130, 14, &year.to_string(), 3, mix(BG_STATS, LAVENDER, k));
            text(c, 130, 42, &n.to_string(), 6, mix(BG_STATS, SKIN, k));
        }
    }

    // Finale: one person without glasses, drawn at double size.
    if t >= GRID_OUT + 0.6 {
        let age = t - (GRID_OUT + 0.6);
        let bounce = if age < 0.3 { ((1.0 - age / 0.3) * 10.0) as i32 } else { 0 };
        let blinking = age > 1.0 && (age - 1.0) % 2.2 < 0.14;
        let pose = Pose {
            lids: if blinking { Lids::Closed } else { Lids::Open },
            mouth: Mouth::Open,
            brows: Brows::Raised,
            look_y: -0.2,
            ..Pose::default()
        };
        let (ox, oy) = (70, 26 - bounce);
        draw_face(
            &mut |px, py, col| {
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    c.put(ox + px * 2 + dx, oy + py * 2 + dy, col);
                }
            },
            &pose,
            0,
            0,
        );
    }
}

// ---------- the whole frame ----------

pub fn frame(c: &mut Canvas, t: f32) {
    if t < A_END + WIPE {
        scene_office(c, t);
    }
    if t >= A_END {
        let reveal = ((t - A_END) / WIPE).clamp(0.0, 1.0);
        let edge = if reveal < 1.0 { (reveal * W as f32) as i32 } else { i32::MAX };
        c.clip_x = edge;
        scene_stats(c, t);
        c.clip_x = i32::MAX;
        if reveal < 1.0 {
            c.rect(edge, 0, 1, H, LIGHT);
        }
    }
    let fade = (t / 0.5).clamp(0.0, 1.0);
    if fade < 1.0 {
        for px in c.r.data.chunks_mut(4) {
            let m = mix(OUTLINE, [px[0], px[1], px[2], 255], fade);
            px[..3].copy_from_slice(&m[..3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(t: f32) -> Raster {
        let mut r = Raster::new(W, H, 1);
        frame(&mut Canvas::new(&mut r), t);
        r
    }

    #[test]
    fn every_second_renders_a_full_opaque_picture() {
        for t in (0..360).map(|i| i as f32 / 10.0) {
            let r = render(t);
            assert_eq!(r.data.len(), (W * H * 4) as usize);
            assert!(t < 0.05 || r.data.chunks(4).all(|p| p[3] == 255), "transparent pixel at {t}");
        }
    }

    #[test]
    fn glasses_go_from_a_third_to_a_half() {
        assert_eq!(glasses_count(10.0), 0);
        assert_eq!(glasses_count(WAVE_2020.0 + WAVE_2020.1 + 0.1), SHARE_2020);
        assert_eq!(glasses_count(WAVE_2050.0 + WAVE_2050.1 + 0.1), SHARE_2050);
        let ranks = ranks();
        assert_eq!(ranks.iter().copied().max(), Some(99));
        assert!(!ranks.iter().enumerate().any(|(_, r)| *r >= 100));
    }

    #[test]
    fn captions_follow_the_timeline() {
        assert_eq!(caption(0.0).0, "intro.a1");
        assert_eq!(caption(13.0).0, "intro.e1");
        assert_eq!(caption(40.0).0, "intro.e4");
    }
}
