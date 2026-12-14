//! GTX 1080 Ti fork: how far the sun's shadows reach (F10, "GTX 1080 Ti"
//! page, or `LARP_SUN_SHADOW_RANGE` and `LARP_SUN_SHADOW_SPLIT`). Off by
//! default: nothing is written unless one of them asks.
//!
//! Build 1.0.2.1 keeps the settings of its four sun shadow cascades in its
//! data, eight floats `[0.96, 0.86, 1.2, 4.0, 0.9, 1.5, 1.2, 7.0]` at image
//! +0x84D_DDE4 (found in memory while the title ran). The fifth (0.9)
//! multiplies the far distance of every cascade: x2 moves the four cutoffs
//! from about 3.5 / 11.3 / 40 / 159 m to 6.9 / 22.6 / 80 / 318 m, x4 to
//! 13.9 / 45 / 160 / 636 m, and the near shadows get softer (the same atlas
//! covers more ground). The first (0.96) splits the distance between the
//! cascades: closer to 1 keeps the near ones tighter (0.99 with x4: 9.3 /
//! 36.7 / 150 / 635 m); above 1 the cascades break. The title reads both
//! each frame, its cascades follow within about a second, and it was not
//! seen writing either back.
//!
//! The block is looked for by its eight values in the image's `.data`, on
//! build 1.0.2.1 only, and used only if they are there once: none or more
//! than one and nothing is written. Its two values as found are kept, to go
//! back to the title's. A thread looks for it while the title loads, then
//! checks it every two seconds and writes again what the title changed; the
//! six values that are never written changed mean the block is no longer
//! the one found, and nothing more is written.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// First 16 hex digits of the BLAKE3 of the build the block was found in.
const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

/// The eight floats of the sun cascades' settings, as the title has them.
pub const SIGNATURE: [f32; 8] = [0.96, 0.86, 1.2, 4.0, 0.9, 1.5, 1.2, 7.0];
/// Where build 1.0.2.1 has them, from the image's base (for the log: the
/// block is found by its values).
const KNOWN_AT: usize = 0x084D_DDE4;
/// The split between the cascades (0.96), a float index in the block.
const SPLIT: usize = 0;
/// The scale of the cascades' distances (0.9).
const SCALE: usize = 4;
/// The four cutoffs the title works out from the block each frame (results,
/// written by the title every frame), from the block's address.
const CUTOFFS_FROM_BLOCK: isize = 0x084D_DB44 - 0x084D_DDE4;

/// The ranges offered, by the menu and by `LARP_SUN_SHADOW_RANGE`: 1 is the
/// title's own.
pub const RANGES: [f64; 5] = [1.0, 1.5, 2.0, 3.0, 4.0];
/// The split the menu's "sharp near" writes.
pub const SHARP_SPLIT: f64 = 0.99;
/// The splits `LARP_SUN_SHADOW_SPLIT` takes as a number (above 1 the
/// cascades break).
const SPLITS: std::ops::RangeInclusive<f64> = 0.90..=0.995;

/// How often the block is looked for, then checked.
const EVERY: Duration = Duration::from_secs(2);
/// The cutoffs said after a change, at most (menus, then the world).
const SAYS: u8 = 3;
/// How long it is looked for before giving up.
const LOOK_FOR: Duration = Duration::from_secs(600);

/// The range asked (the float's bits): 1 for the title's.
static RANGE: AtomicU32 = AtomicU32::new(0x3F80_0000);
/// The split asked (the float's bits): 0 for the title's.
static SPLIT_ASKED: AtomicU32 = AtomicU32::new(0);

static STATE: Mutex<State> = Mutex::new(State::NotInstalled);

enum State {
    NotInstalled,
    /// Not this build.
    OtherBuild,
    Looking {
        data: Span,
        since: Instant,
    },
    Found(Block),
    /// Given up, for this reason.
    NotUsed(String),
}

/// A part of the image: `.data`.
#[derive(Clone, Copy, Debug)]
struct Span {
    from: usize,
    len: usize,
}

/// The block, found once.
#[derive(Debug)]
struct Block {
    /// Its address.
    at: usize,
    /// `.data`: where the cutoffs can be read.
    data: Span,
    /// Its eight floats as found (bits).
    found: [u32; 8],
    /// What this module last wrote to the scale and the split, while it
    /// holds them (none once the title's own is back).
    scale_held: Option<u32>,
    split_held: Option<u32>,
    /// Times the title wrote over a held value.
    rewrites: u32,
    /// After a change, the cutoffs are said when they have settled, and
    /// again when they settle elsewhere (the title's menus have other
    /// cutoffs than its world), this many times more.
    says_left: u8,
    /// The cutoffs said last, and those of the last check.
    said: Option<[f32; 4]>,
    last_cutoffs: Option<[f32; 4]>,
}

/// What a value of the menu or the environment is called in the log.
pub fn range_name(range: f64) -> String {
    if range <= 1.0 {
        "normal".to_owned()
    } else if range.fract() == 0.0 {
        format!("x{range}")
    } else {
        format!("x{range:.1}")
    }
}

/// `LARP_SUN_SHADOW_RANGE`'s value: `normal` (or `off`, `1`), or a range
/// from 1 to 4, as `2`, `x2` or `2x`.
pub fn parse_range(text: &str) -> Option<f64> {
    let t = text.trim().to_ascii_lowercase();
    if matches!(t.as_str(), "normal" | "off" | "game") {
        return Some(1.0);
    }
    let n = t
        .strip_prefix('x')
        .or_else(|| t.strip_suffix('x'))
        .unwrap_or(&t);
    let v = n.trim().parse::<f64>().ok()?;
    (v.is_finite() && (1.0..=4.0).contains(&v)).then_some(v)
}

/// `LARP_SUN_SHADOW_SPLIT`'s value: `game` (or `off`, `0`) for the title's,
/// `sharp near` (or `sharp`) for 0.99, or a split from 0.90 to 0.995.
pub fn parse_split(text: &str) -> Option<f64> {
    let t = text.trim().to_ascii_lowercase();
    match t.as_str() {
        "game" | "off" | "normal" | "0" => Some(0.0),
        "sharp near" | "sharp" | "sharp-near" | "sharp_near" => Some(SHARP_SPLIT),
        _ => t.parse::<f64>().ok().filter(|v| SPLITS.contains(v)),
    }
}

/// The menu's or the environment's range (`None`: the title's own).
pub fn ask_range(range: Option<f64>) {
    let range = range
        .filter(|r| r.is_finite())
        .unwrap_or(1.0)
        .clamp(1.0, 4.0) as f32;
    let before = f32::from_bits(RANGE.swap(range.to_bits(), Relaxed));
    if before != range {
        tracing::info!(
            "shadows: sun shadow range {} asked",
            range_name(f64::from(range))
        );
    }
    apply_now();
}

/// The menu's or the environment's split (`None` or 0: the title's own).
pub fn ask_split(split: Option<f64>) {
    let split = split.filter(|s| SPLITS.contains(s)).unwrap_or(0.0) as f32;
    let before = f32::from_bits(SPLIT_ASKED.swap(split.to_bits(), Relaxed));
    if before != split {
        tracing::info!("shadows: sun shadow split {} asked", split_name(split));
    }
    apply_now();
}

fn split_name(split: f32) -> String {
    if split == 0.0 {
        "of the game".to_owned()
    } else {
        format!("{split}")
    }
}

fn asked() -> (f32, f32) {
    (
        f32::from_bits(RANGE.load(Relaxed)),
        f32::from_bits(SPLIT_ASKED.load(Relaxed)),
    )
}

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the menu shows under both options.
pub fn status() -> String {
    match &*state() {
        State::NotInstalled => "Not looked for.".to_owned(),
        State::OtherBuild => "Game build 1.0.2.1 only: nothing written.".to_owned(),
        State::Looking { .. } => "Looking for the title's cascade settings.".to_owned(),
        State::NotUsed(why) => format!("Not used: {why}."),
        State::Found(block) => match block.cutoffs() {
            Some(c) => format!("Cutoffs now: {} m.", cutoffs_text(c)),
            None => "Found; the cutoffs are not worked out yet.".to_owned(),
        },
    }
}

fn cutoffs_text(c: [f32; 4]) -> String {
    let one = |v: f32| {
        if v < 20.0 {
            format!("{v:.1}")
        } else {
            format!("{v:.0}")
        }
    };
    format!(
        "{} / {} / {} / {}",
        one(c[0]),
        one(c[1]),
        one(c[2]),
        one(c[3])
    )
}

/// Starts looking for the block when the image is build 1.0.2.1 (else
/// nothing is ever written). Call before the title runs, after the
/// settings are read.
pub fn install_for(blake3_hex: &str, base: usize) {
    let (range, split) = asked();
    let asked_any = range != 1.0 || split != 0.0;
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        *state() = State::OtherBuild;
        if asked_any {
            tracing::warn!("shadows: sun shadow range: game build 1.0.2.1 only, nothing written");
        }
        return;
    }
    // SAFETY: `base` maps the title's image, headers included.
    let Some(data) = (unsafe { data_section(base) }) else {
        *state() = State::NotUsed("no .data in the title's image".to_owned());
        tracing::warn!(
            "shadows: sun shadow range: no .data section in the title's image, nothing written"
        );
        return;
    };
    *state() = State::Looking {
        data,
        since: Instant::now(),
    };
    if asked_any {
        tracing::info!(
            "shadows: sun shadow range {}, split {}: looking for the title's cascade settings",
            range_name(f64::from(range)),
            split_name(split)
        );
    }
    let spawned = std::thread::Builder::new()
        .name("sun shadow range".to_owned())
        .spawn(move || {
            while let Some(wait) = tick(base) {
                std::thread::sleep(wait);
            }
        });
    if let Err(e) = spawned {
        *state() = State::NotUsed("its thread did not start".to_owned());
        tracing::warn!(error = %e, "shadows: sun shadow range: thread not started, nothing written");
    }
}

/// One look or check; how long to wait for the next, `None` to stop.
fn tick(base: usize) -> Option<Duration> {
    let looking = match &*state() {
        State::Looking { data, since } => Some((*data, *since)),
        _ => None,
    };
    // The look without the lock: the menu's status and choices do not wait
    // for it.
    // SAFETY: `.data` of the mapped image; only its readable regions are
    // read.
    let hits = looking.map(|(data, _)| unsafe { find_in_memory(data) });
    let mut state = state();
    match &mut *state {
        State::Looking { .. } => {
            let (Some((data, since)), Some(hits)) = (looking, hits) else {
                return Some(EVERY);
            };
            match hits.as_slice() {
                [] if since.elapsed() < LOOK_FOR => Some(EVERY),
                [] => {
                    tracing::warn!(
                        "shadows: sun shadow range: the title's cascade settings were not found in {} s, nothing written",
                        LOOK_FOR.as_secs()
                    );
                    *state = State::NotUsed("not found in the title's data".to_owned());
                    None
                }
                [at] => {
                    let at = *at;
                    // SAFETY: the block's 32 bytes, in `.data`, just read.
                    if !unsafe { writable(at, 32) } {
                        tracing::warn!(
                            "shadows: sun shadow range: the block's page is not writable, nothing written"
                        );
                        *state = State::NotUsed("its page is not writable".to_owned());
                        return None;
                    }
                    // SAFETY: as above.
                    let found = unsafe { read_block(at) };
                    let mut block = Block::new(at, data, found);
                    let where_ = if at.wrapping_sub(base) == KNOWN_AT {
                        String::new()
                    } else {
                        format!(" (not at +{KNOWN_AT:#x})")
                    };
                    tracing::info!(
                        "shadows: sun cascade settings found at title+{:#x}{where_}: scale {}, split {}",
                        at.wrapping_sub(base),
                        f32::from_bits(found[SCALE]),
                        f32::from_bits(found[SPLIT])
                    );
                    let (range, split) = asked();
                    // SAFETY: the block, found once and writable.
                    unsafe { block.apply(range, split) };
                    *state = State::Found(block);
                    Some(EVERY)
                }
                many => {
                    tracing::warn!(
                        "shadows: sun shadow range: the title's cascade settings found {} times, nothing written",
                        many.len()
                    );
                    *state =
                        State::NotUsed(format!("found {} times in the title's data", many.len()));
                    None
                }
            }
        }
        State::Found(block) => {
            // SAFETY: the block, found once and writable; read before any write.
            let now = unsafe { read_block(block.at) };
            if !block.same_block(&now) {
                tracing::warn!(
                    "shadows: sun shadow range: the title's cascade settings changed around the values written, \
                     nothing more written"
                );
                *state = State::NotUsed("the block changed".to_owned());
                return None;
            }
            let (range, split) = asked();
            // SAFETY: as above.
            unsafe { block.apply(range, split) };
            block.say_cutoffs();
            Some(EVERY)
        }
        State::NotInstalled | State::OtherBuild | State::NotUsed(_) => None,
    }
}

/// A change from the menu, written at once when the block is known (the
/// thread would write it at its next check).
fn apply_now() {
    if let State::Found(block) = &mut *state() {
        let (range, split) = asked();
        // SAFETY: the block, found once and writable; the thread checks it
        // under the same lock.
        unsafe { block.apply(range, split) };
    }
}

impl Block {
    fn new(at: usize, data: Span, found: [u32; 8]) -> Block {
        Block {
            at,
            data,
            found,
            scale_held: None,
            split_held: None,
            rewrites: 0,
            says_left: 0,
            said: None,
            last_cutoffs: None,
        }
    }

    /// The six values never written are still the ones found (the two
    /// written may be anything).
    fn same_block(&self, now: &[u32; 8]) -> bool {
        (0..8)
            .filter(|&i| i != SCALE && i != SPLIT)
            .all(|i| now[i] == self.found[i])
    }

    /// The scale and the split for this range and split (bits).
    fn wanted(&self, range: f32, split: f32) -> (u32, u32) {
        let scale = if range == 1.0 {
            self.found[SCALE]
        } else {
            (f32::from_bits(self.found[SCALE]) * range).to_bits()
        };
        let split = if split == 0.0 {
            self.found[SPLIT]
        } else {
            split.to_bits()
        };
        (scale, split)
    }

    /// Writes what is asked where it differs. A value the title has as it
    /// found it and that nothing asks to change is never written.
    ///
    /// # Safety
    /// `self.at` is the block, writable.
    unsafe fn apply(&mut self, range: f32, split: f32) {
        let (scale_to, split_to) = self.wanted(range, split);
        // SAFETY: the caller's block.
        let (scale_now, split_now) = unsafe { (read(self.at, SCALE), read(self.at, SPLIT)) };
        let mut wrote = false;
        for (i, to, now, held) in [
            (SCALE, scale_to, scale_now, &mut self.scale_held),
            (SPLIT, split_to, split_now, &mut self.split_held),
        ] {
            let own = to == self.found[i];
            if now == to {
                if own {
                    *held = None;
                }
                continue;
            }
            if own && held.is_none() {
                // The title's own value asked and never changed by us: the
                // title's to keep.
                continue;
            }
            if held.is_some_and(|h| h != now) {
                self.rewrites += 1;
                if self.rewrites == 1 {
                    tracing::info!(
                        "shadows: sun shadow range: the title changed its cascade setting {i} to {}, written again \
                         (said once)",
                        f32::from_bits(now)
                    );
                }
            }
            // SAFETY: the caller's block.
            unsafe { write(self.at, i, to) };
            *held = (!own).then_some(to);
            wrote = true;
        }
        if wrote {
            self.says_left = SAYS;
            self.said = None;
            self.last_cutoffs = None;
            tracing::info!(
                "shadows: sun shadow range {} (scale {} -> {}), split {} ({})",
                range_name(f64::from(range)),
                f32::from_bits(self.found[SCALE]),
                f32::from_bits(scale_to),
                split_name(split),
                f32::from_bits(split_to)
            );
        }
    }

    /// The four cutoffs the title worked out, if they look like distances.
    fn cutoffs(&self) -> Option<[f32; 4]> {
        let at = self.at.checked_add_signed(CUTOFFS_FROM_BLOCK)?;
        if at < self.data.from || at + 16 > self.data.from + self.data.len {
            return None;
        }
        // SAFETY: 16 bytes of `.data`, beside the block (results the title
        // writes every frame).
        let c: [f32; 4] = std::array::from_fn(|i| f32::from_bits(unsafe { read(at, i) }));
        let plausible = c
            .iter()
            .all(|v| v.is_finite() && *v > 0.0 && *v < 100_000.0)
            && c.windows(2).all(|w| w[0] < w[1]);
        plausible.then_some(c)
    }

    /// After a change, the cutoffs in the log when two checks agree and
    /// they are not the ones said last.
    fn say_cutoffs(&mut self) {
        if self.says_left == 0 {
            return;
        }
        let Some(c) = self.cutoffs() else { return };
        let near = |l: [f32; 4], tolerance: f32| {
            l.iter().zip(c).all(|(a, b)| (a - b).abs() <= tolerance * b)
        };
        let settled = self.last_cutoffs.is_some_and(|l| near(l, 0.02));
        self.last_cutoffs = Some(c);
        if settled && !self.said.is_some_and(|s| near(s, 0.05)) {
            self.says_left -= 1;
            self.said = Some(c);
            let (range, split) = asked();
            tracing::info!(
                "shadows: sun shadow range {}{} (cutoffs {} m)",
                range_name(f64::from(range)),
                if split == 0.0 {
                    String::new()
                } else {
                    format!(", split {split}")
                },
                cutoffs_text(c)
            );
        }
    }
}

/// Where the eight floats are, as float indices into `words`.
pub fn find_in(words: &[u32]) -> Vec<usize> {
    let bits = SIGNATURE.map(f32::to_bits);
    if words.len() < 8 {
        return Vec::new();
    }
    (0..=words.len() - 8)
        .filter(|&i| words[i] == bits[0] && words[i..i + 8] == bits)
        .collect()
}

/// `.data` of the image at `base`, from its section table.
///
/// # Safety
/// `base` maps a PE image, headers included.
unsafe fn data_section(base: usize) -> Option<Span> {
    // SAFETY: the caller's headers; every offset is checked against the
    // first page.
    unsafe {
        if ((base) as *const u16).read_unaligned() != 0x5A4D {
            return None;
        }
        let pe = ((base + 0x3C) as *const u32).read_unaligned() as usize;
        if pe > 0x800 || ((base + pe) as *const u32).read_unaligned() != 0x0000_4550 {
            return None;
        }
        let sections = ((base + pe + 6) as *const u16).read_unaligned() as usize;
        let optional = ((base + pe + 20) as *const u16).read_unaligned() as usize;
        let table = base + pe + 24 + optional;
        for n in 0..sections.min(96) {
            let s = table + 40 * n;
            if s + 40 > base + 0x1000 {
                return None;
            }
            let name = (s as *const [u8; 8]).read_unaligned();
            if &name[..6] == b".data\0" {
                let len = ((s + 8) as *const u32).read_unaligned() as usize;
                let rva = ((s + 12) as *const u32).read_unaligned() as usize;
                return Some(Span {
                    from: base + rva,
                    len,
                });
            }
        }
        None
    }
}

/// Every place of the signature in `span`'s committed, readable memory.
///
/// # Safety
/// `span` lies in this process's address space.
unsafe fn find_in_memory(span: Span) -> Vec<usize> {
    let mut hits = Vec::new();
    // SAFETY: the caller's span; only what VirtualQuery says is readable.
    for (from, len) in unsafe { readable(span) } {
        const CHUNK: usize = 4 << 20;
        let mut buf = vec![0u32; CHUNK / 4 + 8];
        let mut off = 0;
        while off + 32 <= len {
            let n = (len - off).min(CHUNK + 28) / 4;
            // SAFETY: inside one readable run of the span.
            unsafe {
                std::ptr::copy_nonoverlapping((from + off) as *const u32, buf.as_mut_ptr(), n)
            };
            hits.extend(find_in(&buf[..n]).into_iter().map(|i| from + off + 4 * i));
            off += CHUNK;
        }
    }
    hits.sort_unstable();
    hits.dedup();
    hits
}

/// The runs of `span` that are committed and readable (adjacent regions
/// joined), aligned to 4 bytes.
///
/// # Safety
/// `span` lies in this process's address space.
unsafe fn readable(span: Span) -> Vec<(usize, usize)> {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEMORY_BASIC_INFORMATION, VirtualQuery};
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let end = span.from + span.len;
    let mut at = span.from & !3;
    while at < end {
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a query of this process's memory into a local.
        let got = unsafe { VirtualQuery(at as *const _, &mut info, std::mem::size_of_val(&info)) };
        if got == 0 {
            break;
        }
        let region_end = (info.BaseAddress as usize + info.RegionSize).min(end);
        if info.State == MEM_COMMIT && readable_protection(info.Protect) {
            match runs.last_mut() {
                Some((from, len)) if *from + *len == at => *len = region_end - *from,
                _ => runs.push((at, region_end - at)),
            }
        }
        at = region_end;
    }
    runs
}

fn readable_protection(protect: u32) -> bool {
    const GUARD: u32 = 0x100;
    protect & GUARD == 0 && matches!(protect & 0xFF, 0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80)
}

/// `len` bytes at `at` all lie in writable pages.
///
/// # Safety
/// `at` lies in this process's address space.
unsafe fn writable(at: usize, len: usize) -> bool {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEMORY_BASIC_INFORMATION, VirtualQuery};
    let mut p = at;
    while p < at + len {
        let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: a query of this process's memory into a local.
        if unsafe { VirtualQuery(p as *const _, &mut info, std::mem::size_of_val(&info)) } == 0 {
            return false;
        }
        const GUARD: u32 = 0x100;
        let ok = info.State == MEM_COMMIT
            && info.Protect & GUARD == 0
            && matches!(info.Protect & 0xFF, 0x04 | 0x08 | 0x40 | 0x80);
        if !ok {
            return false;
        }
        p = info.BaseAddress as usize + info.RegionSize;
    }
    true
}

/// # Safety
/// `at` is a block of eight readable floats.
unsafe fn read_block(at: usize) -> [u32; 8] {
    // SAFETY: the caller's block.
    std::array::from_fn(|i| unsafe { read(at, i) })
}

/// # Safety
/// `at + 4 * i` is a readable float.
unsafe fn read(at: usize, i: usize) -> u32 {
    // SAFETY: the caller's float; the title may write it, an aligned 4-byte
    // read sees one value or the other.
    unsafe { ((at + 4 * i) as *const u32).read_volatile() }
}

/// # Safety
/// `at + 4 * i` is a writable float the title reads.
unsafe fn write(at: usize, i: usize, bits: u32) {
    // SAFETY: the caller's float; an aligned 4-byte store.
    unsafe { ((at + 4 * i) as *mut u32).write_volatile(bits) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block_words() -> Vec<u32> {
        let mut words = vec![0x4120_0000u32; 64];
        words[20..28].copy_from_slice(&SIGNATURE.map(f32::to_bits));
        words
    }

    #[test]
    fn the_signature_is_found_once_or_not_used() {
        let mut words = block_words();
        assert_eq!(find_in(&words), vec![20]);
        assert!(find_in(&words[..27]).is_empty());
        words[40..48].copy_from_slice(&SIGNATURE.map(f32::to_bits));
        assert_eq!(find_in(&words), vec![20, 40]);
        // One value off: not the block.
        let mut words = block_words();
        words[26] = 1.25f32.to_bits();
        assert!(find_in(&words).is_empty());
    }

    #[test]
    fn found_in_this_processs_memory() {
        let words = block_words();
        let span = Span {
            from: words.as_ptr() as usize,
            len: words.len() * 4,
        };
        // SAFETY: a local vector.
        let hits = unsafe { find_in_memory(span) };
        assert_eq!(hits, vec![words.as_ptr() as usize + 80]);
        // SAFETY: as above.
        assert!(unsafe { writable(hits[0], 32) });
    }

    #[test]
    fn the_variables_values() {
        assert_eq!(parse_range("normal"), Some(1.0));
        assert_eq!(parse_range("off"), Some(1.0));
        assert_eq!(parse_range("4"), Some(4.0));
        assert_eq!(parse_range("x1.5"), Some(1.5));
        assert_eq!(parse_range("2x"), Some(2.0));
        assert_eq!(parse_range("8"), None);
        assert_eq!(parse_range("0.5"), None);
        assert_eq!(parse_range("far"), None);
        assert_eq!(parse_split("game"), Some(0.0));
        assert_eq!(parse_split("sharp near"), Some(0.99));
        assert_eq!(parse_split("0.98"), Some(0.98));
        // Above 1 the cascades break.
        assert_eq!(parse_split("1.01"), None);
        assert_eq!(parse_split("0.5"), None);
        assert_eq!(range_name(1.0), "normal");
        assert_eq!(range_name(4.0), "x4");
        assert_eq!(range_name(1.5), "x1.5");
    }

    /// Normal writes nothing; a range scales the value found; back to
    /// normal puts the found value back and then leaves it to the title;
    /// a value the title wrote over a held one is written again.
    #[test]
    fn writes_only_what_is_asked_and_puts_the_titles_back() {
        let mut words = block_words();
        let at = words.as_mut_ptr() as usize + 80;
        let data = Span {
            from: words.as_ptr() as usize,
            len: words.len() * 4,
        };
        // SAFETY: a local vector holding the block.
        let found = unsafe { read_block(at) };
        let mut block = Block::new(at, data, found);
        let scale = |b: &Block| f32::from_bits(unsafe { read(b.at, SCALE) });
        let split = |b: &Block| f32::from_bits(unsafe { read(b.at, SPLIT) });
        unsafe { block.apply(1.0, 0.0) };
        assert_eq!((scale(&block), split(&block)), (0.9, 0.96));
        assert_eq!(block.says_left, 0);
        unsafe { block.apply(4.0, 0.0) };
        assert_eq!((scale(&block), split(&block)), (0.9 * 4.0, 0.96));
        unsafe { block.apply(4.0, 0.99) };
        assert_eq!((scale(&block), split(&block)), (0.9 * 4.0, 0.99));
        // The title writes its own back: written again.
        unsafe { write(at, SCALE, 0.9f32.to_bits()) };
        let now = unsafe { read_block(at) };
        assert!(block.same_block(&now));
        unsafe { block.apply(4.0, 0.99) };
        assert_eq!(scale(&block), 0.9 * 4.0);
        assert_eq!(block.rewrites, 1);
        // Back to normal: the values found, then the title's to change.
        unsafe { block.apply(1.0, 0.0) };
        assert_eq!((scale(&block), split(&block)), (0.9, 0.96));
        unsafe { write(at, SCALE, 1.1f32.to_bits()) };
        unsafe { block.apply(1.0, 0.0) };
        assert_eq!(scale(&block), 1.1);
        // A neighbour changed: not the block any more.
        unsafe { write(at, 7, 6.0f32.to_bits()) };
        assert!(!block.same_block(&unsafe { read_block(at) }));
    }

    #[test]
    fn cutoffs_are_read_inside_data_when_plausible() {
        let mut words = vec![0u32; 512];
        let block_at = 200;
        words[block_at..block_at + 8].copy_from_slice(&SIGNATURE.map(f32::to_bits));
        // The cutoffs, 0x2A0 bytes before the block.
        let c_at = block_at - 168;
        let base = words.as_mut_ptr() as usize;
        let at = base + 4 * block_at;
        // SAFETY: a local vector holding the block.
        let found = unsafe { read_block(at) };
        // A `.data` that starts at the block: the cutoffs are not in it.
        let block = Block::new(at, Span { from: at, len: 32 }, found);
        assert_eq!(block.cutoffs(), None);
        // Zeros: not worked out yet.
        let block = Block::new(
            at,
            Span {
                from: base,
                len: 4 * 512,
            },
            found,
        );
        assert_eq!(block.cutoffs(), None);
        for (i, v) in [3.475f32, 11.3, 39.96, 158.9].into_iter().enumerate() {
            // SAFETY: inside the local vector.
            unsafe { write(base, c_at + i, v.to_bits()) };
        }
        assert_eq!(block.cutoffs(), Some([3.475, 11.3, 39.96, 158.9]));
        // Said once settled, not again for the same, again elsewhere.
        let mut block = block;
        block.says_left = SAYS;
        block.say_cutoffs();
        assert_eq!(block.says_left, SAYS);
        block.say_cutoffs();
        assert_eq!((block.says_left, block.said), (SAYS - 1, block.cutoffs()));
        block.say_cutoffs();
        assert_eq!(block.says_left, SAYS - 1);
        for (i, v) in [13.9f32, 45.2, 159.8, 635.5].into_iter().enumerate() {
            // SAFETY: inside the local vector.
            unsafe { write(base, c_at + i, v.to_bits()) };
        }
        block.say_cutoffs();
        block.say_cutoffs();
        assert_eq!(block.says_left, SAYS - 2);
        assert_eq!(
            cutoffs_text([3.475, 11.3, 39.96, 158.9]),
            "3.5 / 11.3 / 40 / 159"
        );
        drop(words);
    }
}
