//! GTX 1080 Ti fork: "relief", an occlusion of the indirect light taken from
//! the picture's depth, for cards whose rays find nothing.
//!
//! With rays, the title's diffuse indirect light (its screen probes, the
//! irradiance cache) is occluded by the scene: under a car, a porch, a tree,
//! in the corners of a room and between houses the sky's light is weaker.
//! Without structures every probe ray misses, so the sky lights every point
//! as if it stood in the open: the picture is flat wherever the sun does not
//! reach. The stand-in of `crate::ambient` raises that light and shades its
//! own share in small creases only (0.6 m), and outdoors by day the title's
//! own light, kept whole, is above it: there nothing is occluded.
//!
//! With relief on, the stand-in's last program (`raise`, right after the
//! title's resolve of the diffuse light) multiplies all of the diffuse
//! indirect light it leaves, the title's share too, by how open each point
//! is within a few metres, from the depth: a horizon-weighted sum over a
//! spiral of 16 samples (as the creases, wider and stronger), at two scales
//! (contact and the whole radius), its pattern turned each frame so that the
//! upscaler's temporal accumulation smooths it. The sun's direct light and
//! the reflections are left alone. It needs the stand-in on
//! (`LARP_AMBIENT`).
//!
//! `LARP_RELIEF=<strength>[,<radius in metres>]` (unset, 0 or `off`: off,
//! the default); F10 "Relief" on the GTX 1080 Ti page (off, soft, normal,
//! strong), live; `relief=<strength>` in `LARP_AMBIENT_LIVE`'s file.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

/// The strengths F10 offers: off, soft, normal, strong.
pub const STRENGTHS: [f64; 4] = [0.0, 0.6, 1.0, 1.6];
/// The radius without a second number, in metres.
const RADIUS: f32 = 2.5;
const TOP: f32 = 4.0;

/// `<strength>[,<radius>]`: the strength (0 to 4; `off`: 0) and the radius
/// (0.25 to 20 m); `None` if it is neither.
pub fn parse(spec: &str) -> Option<[f32; 2]> {
    let spec = spec.trim();
    if spec.is_empty() || spec.eq_ignore_ascii_case("off") {
        return Some([0.0, RADIUS]);
    }
    let mut parts = spec.split(',');
    let word = parts.next()?.trim();
    let strength = match word.to_ascii_lowercase().as_str() {
        "soft" => 0.6,
        "normal" | "on" => 1.0,
        "strong" => 1.6,
        _ => word.parse::<f32>().ok().filter(|v| v.is_finite() && (0.0..=TOP).contains(v))?,
    };
    let radius = match parts.next() {
        Some(r) => r.trim().parse::<f32>().ok().filter(|v| v.is_finite() && (0.25..=20.0).contains(v))?,
        None => RADIUS,
    };
    if parts.next().is_some() {
        return None;
    }
    Some([strength, radius])
}

fn from_env() -> [f32; 2] {
    static SET: OnceLock<[f32; 2]> = OnceLock::new();
    *SET.get_or_init(|| {
        let text = std::env::var("LARP_RELIEF").unwrap_or_default();
        parse(&text).unwrap_or_else(|| {
            tracing::warn!(set = %text, "LARP_RELIEF is not <strength>[,<radius in metres>]: off");
            [0.0, RADIUS]
        })
    })
}

fn cell() -> &'static AtomicU32 {
    static NOW: OnceLock<AtomicU32> = OnceLock::new();
    NOW.get_or_init(|| AtomicU32::new(from_env()[0].to_bits()))
}

/// The strength now (0: off).
pub fn strength() -> f32 {
    f32::from_bits(cell().load(Ordering::Relaxed))
}

/// The radius, in metres.
pub fn radius() -> f32 {
    from_env()[1]
}

/// F10: a strength, or `None` for the environment's.
pub fn ask(value: Option<f64>) {
    let v = value.map_or(from_env()[0], |v| (v as f32).clamp(0.0, TOP));
    let was = cell().swap(v.to_bits(), Ordering::Relaxed);
    if was != v.to_bits() {
        tracing::info!(strength = v, radius = radius(), "relief (occlusion of the indirect light from depth): set");
    }
}

/// The live file's `relief=` (as `LARP_RELIEF`'s first number).
pub fn set_live(spec: &str) {
    match parse(spec) {
        Some([s, _]) => ask(Some(f64::from(s))),
        None => tracing::warn!(set = %spec, "relief= is not a strength: unchanged"),
    }
}

/// F10's status line.
pub fn status() -> String {
    let s = strength();
    if s == 0.0 {
        "off".to_owned()
    } else {
        format!("on: strength {s}, radius {} m (needs the ambient stand-in)", radius())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_words_numbers_and_a_radius() {
        assert_eq!(parse(""), Some([0.0, RADIUS]));
        assert_eq!(parse("off"), Some([0.0, RADIUS]));
        assert_eq!(parse("strong"), Some([1.6, RADIUS]));
        assert_eq!(parse("1"), Some([1.0, RADIUS]));
        assert_eq!(parse("0.8,4"), Some([0.8, 4.0]));
        assert_eq!(parse("9"), None);
        assert_eq!(parse("1,100"), None);
        assert_eq!(parse("1,2,3"), None);
        assert_eq!(parse("x"), None);
    }
}
