//! Vivid colours, as far apart as possible in OKLab (distances there match what the eye sees).

type Lab = [f32; 3];

/// xorshift64*: small, and plenty for picking colours.
pub struct Rng(u64);

impl Rng {
    /// Seeded from any text (FNV-1a).
    pub fn from_text(text: &str) -> Self {
        Rng(fnv(text) | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, (self.next() % (i as u64 + 1)) as usize);
        }
    }
}

pub fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

fn to_linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn lab([r, g, b]: [u8; 3]) -> Lab {
    let (r, g, b) = (to_linear(r), to_linear(g), to_linear(b));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// The sRGB colour at this lightness, chroma and hue, when a screen can show it.
fn rgb(l: f32, c: f32, h: f32) -> Option<[u8; 3]> {
    let (a, b) = (c * h.cos(), c * h.sin());
    let x = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let y = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let z = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let linear = [
        4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z,
        -1.268_438 * x + 2.609_757_4 * y - 0.341_319_38 * z,
        -0.004_196_086_3 * x - 0.703_418_6 * y + 1.707_614_7 * z,
    ];
    if linear.iter().any(|v| !(-0.001..=1.001).contains(v)) {
        return None;
    }
    Some(linear.map(|v| {
        let v = v.clamp(0.0, 1.0);
        let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (v * 255.0).round() as u8
    }))
}

/// One vivid colour: a random hue and lightness, as saturated as a screen shows it.
fn vivid(rng: &mut Rng) -> [u8; 3] {
    loop {
        let (l, h) = (0.55 + 0.30 * rng.unit(), std::f32::consts::TAU * rng.unit());
        // Dark yellows are olive and brown: keep only the bright ones.
        if (1.1..2.4).contains(&h) && l < 0.76 {
            continue;
        }
        let mut c = 0.23;
        while c >= 0.13 {
            if let Some(found) = rgb(l, c, h) {
                return found;
            }
            c -= 0.01;
        }
    }
}

/// `n` colours, each the farthest from those before it and from `taken`, in random order.
pub fn palette(n: usize, taken: &[[u8; 3]], rng: &mut Rng) -> Vec<[u8; 3]> {
    let pool: Vec<([u8; 3], Lab)> = (0..(n * 6).max(240)).map(|_| vivid(rng)).map(|c| (c, lab(c))).collect();
    let gap = |a: Lab, b: Lab| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
    let mut nearest = vec![f32::INFINITY; pool.len()];
    let mark = |nearest: &mut Vec<f32>, at: Lab| {
        for (d, (_, p)) in nearest.iter_mut().zip(&pool) {
            *d = d.min(gap(*p, at));
        }
    };
    for t in taken {
        mark(&mut nearest, lab(*t));
    }
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        // The pool is random, so its first colour is a random start.
        let mut best = 0;
        for i in 1..pool.len() {
            if nearest[i] > nearest[best] {
                best = i;
            }
        }
        out.push(pool[best].0);
        mark(&mut nearest, pool[best].1);
    }
    rng.shuffle(&mut out);
    out
}

pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn parse(hex: &str) -> Option<[u8; 3]> {
    let v = u32::from_str_radix(hex.strip_prefix('#').filter(|h| h.len() == 6)?, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_palettes_are_well_apart_and_change_with_the_seed() {
        for seed in 0..50 {
            for n in [2, 5, 12, 24] {
                let p = palette(n, &[], &mut Rng::from_text(&seed.to_string()));
                let floor = match n { 2 => 0.25, 5 => 0.15, 12 => 0.09, _ => 0.06 };
                for i in 0..n {
                    for j in 0..i {
                        let (a, b) = (lab(p[i]), lab(p[j]));
                        let d = (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
                        assert!(d > floor, "seed {seed} n {n}: {} {} {d}", hex(p[i]), hex(p[j]));
                    }
                }
            }
        }
        let one = |s: &str| palette(1, &[], &mut Rng::from_text(s));
        assert_ne!(one("a"), one("b"));
    }

    #[test]
    fn taken_colors_are_avoided() {
        let taken = palette(6, &[], &mut Rng::from_text("x"));
        for c in palette(6, &taken, &mut Rng::from_text("y")) {
            assert!(!taken.contains(&c));
        }
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(parse(&hex([1, 171, 255])), Some([1, 171, 255]));
        assert_eq!(parse("red"), None);
    }
}
