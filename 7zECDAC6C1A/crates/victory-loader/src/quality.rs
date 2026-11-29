//! (KLBF Lab, 29/11, Low performance) Four of the title's quality values, each off without its switch:
//! `KLBF_LOD_SCALE`, `KLBF_SMALL_CULL`, `KLBF_VEHICLE_LOD_BIAS` and `KLBF_SHADOW_MAX`. Our
//! launcher's Low performance preset sets them (idea: ToLIManl/VIctory-Hydra's Max-FPS preset; the
//! places and the way of changing them are ours, found in the title).
//!
//! What the title does (game_scarlett_master.exe 1.0.2.1, image offsets):
//!
//! - +0x22434a0 applies its graphics settings (also [`crate::frame_rate`], [`crate::resolution`]).
//!   It loads three floats of the settings object into xmm0 with `vmovss xmm0, [rsi+disp32]`:
//!   +0xd4 at +0x224360a, stored and handed to +0x5edebc0, which makes a distance of it
//!   (`min(v, 1) * 950 + 50` metres, 0 below 0): how far the world keeps its detail;
//!   +0x10c at +0x2243651, stored at +0x684984c: the size under which small objects are culled;
//!   +0x184 at +0x2243720, handed to +0x5eef340, which stores it: the vehicles' detail bias.
//!   Here only that load changes, to a `vmovss xmm0, [rip+disp32]` of the same length reading
//!   our value from a page of ours near the image; the store and the call after it stay the title's,
//!   and the settings object is never written (nothing of ours can reach the player's settings).
//! - +0x1ce8bb0 picks the shadow map size: a table of four sizes by level at +0x63deff8
//!   (1536, 1280, 2048, 4096), halved in one case, the atlas four times as wide. Here each entry
//!   is capped at `KLBF_SHADOW_MAX`.
//!
//! Every place is compared byte for byte first; one that differs (another build) is left alone,
//! said so.

/// A float load of the settings object to replace: where, what, and the bytes there (the load,
/// then the instruction after it, compared too; only the load's 8 bytes are rewritten).
pub struct Load {
    pub at: usize,
    pub what: &'static str,
    pub switch: &'static str,
    pub range: (f32, f32),
    pub bytes: &'static [u8],
}

const LOAD_LEN: usize = 8;

pub const LOADS: [Load; 3] = [
    Load {
        at: 0x224360a,
        what: "world detail distance",
        switch: "KLBF_LOD_SCALE",
        range: (0.05, 1.0),
        // vmovss xmm0, [rsi+0xd4] ; vmovss [rip+..], xmm0
        bytes: &[0xc5, 0xfa, 0x10, 0x86, 0xd4, 0x00, 0x00, 0x00, 0xc5, 0xfa, 0x11, 0x05, 0xe6, 0xab, 0xf1, 0x07],
    },
    Load {
        at: 0x2243651,
        what: "small object cull size",
        switch: "KLBF_SMALL_CULL",
        range: (0.25, 16.0),
        // vmovss xmm0, [rsi+0x10c] ; vmovss [rip+..], xmm0
        bytes: &[0xc5, 0xfa, 0x10, 0x86, 0x0c, 0x01, 0x00, 0x00, 0xc5, 0xfa, 0x11, 0x05, 0xeb, 0x61, 0x60, 0x04],
    },
    Load {
        at: 0x2243720,
        what: "vehicle detail bias",
        switch: "KLBF_VEHICLE_LOD_BIAS",
        range: (-2.0, 4.0),
        // vmovss xmm0, [rsi+0x184] ; call
        bytes: &[0xc5, 0xfa, 0x10, 0x86, 0x84, 0x01, 0x00, 0x00, 0xe8, 0x13, 0xbc, 0xca, 0x03],
    },
];

/// The shadow map sizes by level.
pub const SHADOW_TABLE: usize = 0x63deff8;
pub const SHADOW_SIZES: [u32; 4] = [1536, 1280, 2048, 4096];

/// A value inside `range`, `None` otherwise (and for anything that is not a number).
pub fn parse_value(spec: &str, (lo, hi): (f32, f32)) -> Option<f32> {
    spec.trim().parse::<f32>().ok().filter(|v| v.is_finite() && (lo..=hi).contains(v))
}

/// `KLBF_SHADOW_MAX`: a power of two from 512 to 4096.
pub fn parse_shadow_max(spec: &str) -> Option<u32> {
    spec.trim().parse::<u32>().ok().filter(|v| v.is_power_of_two() && (512..=4096).contains(v))
}

/// The table capped at `max`.
pub fn shadow_table(max: u32) -> [u32; 4] {
    SHADOW_SIZES.map(|s| s.min(max))
}

/// `vmovss xmm0, [rip+disp32]` for a value at `value_at`, the load being at `at`.
pub fn load_code(at: usize, value_at: usize) -> Option<[u8; LOAD_LEN]> {
    let disp = i32::try_from(value_at as i64 - (at + LOAD_LEN) as i64).ok()?.to_le_bytes();
    Some([0xc5, 0xfa, 0x10, 0x05, disp[0], disp[1], disp[2], disp[3]])
}

fn asked<T>(name: &str, parse: impl Fn(&str) -> Option<T>, expected: &str) -> Option<T> {
    let spec = std::env::var(name).ok()?;
    let v = parse(&spec);
    if v.is_none() {
        eprintln!("KLBF: {name}={spec}: expected {expected}; left as the title has it");
    }
    v
}

/// Applies the switches that are set.
///
/// # Safety
/// The image of `size` bytes at `base` stays mapped and no thread runs its code yet.
#[cfg(windows)]
pub unsafe fn apply_asked(base: usize, size: usize) {
    let values: Vec<(&Load, f32)> = LOADS
        .iter()
        .filter_map(|l| Some((l, asked(l.switch, |s| parse_value(s, l.range), &format!("{} to {}", l.range.0, l.range.1))?)))
        .collect();
    if !values.is_empty() {
        match crate::tls::near(base, size) {
            Ok(page) => {
                for (i, (load, v)) in values.iter().enumerate() {
                    let slot = page as usize + i * 4;
                    // SAFETY: our fresh page of 4096 bytes, read-write, kept for the process.
                    unsafe { (slot as *mut f32).write(*v) };
                    let done = if load.at + load.bytes.len() > size {
                        Err("outside the image".to_owned())
                    } else if let Some(code) = load_code(base + load.at, slot) {
                        // SAFETY: the caller's promise; the bytes are compared first.
                        unsafe { crate::callhook::patch_bytes(base + load.at, load.bytes, &code) }.map_err(|e| e.to_string())
                    } else {
                        Err("our page is out of rel32 reach".to_owned())
                    };
                    report(load.what, load.switch, &format!("{v}"), load.at, done);
                }
            }
            Err(e) => tracing::warn!(error = %e, "quality: no page near the image, none of KLBF_LOD_SCALE / KLBF_SMALL_CULL / KLBF_VEHICLE_LOD_BIAS applied"),
        }
    }
    if let Some(max) = asked("KLBF_SHADOW_MAX", parse_shadow_max, "512, 1024, 2048 or 4096") {
        let bytes = |t: [u32; 4]| t.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<u8>>();
        let done = if SHADOW_TABLE + 16 > size {
            Err("outside the image".to_owned())
        } else {
            // SAFETY: the caller's promise; the bytes are compared first.
            unsafe { crate::callhook::patch_bytes(base + SHADOW_TABLE, &bytes(SHADOW_SIZES), &bytes(shadow_table(max))) }.map_err(|e| e.to_string())
        };
        report("shadow map sizes", "KLBF_SHADOW_MAX", &format!("{:?}", shadow_table(max)), SHADOW_TABLE, done);
    }
}

#[cfg(windows)]
fn report(what: &str, switch: &str, value: &str, at: usize, done: Result<(), String>) {
    let offset = format!("{at:#x}");
    match &done {
        Ok(()) => tracing::info!(site = %offset, what, switch, value, "quality: patched"),
        Err(why) => tracing::warn!(site = %offset, what, switch, why, "quality: not patched (another build of the title?)"),
    }
    println!("quality: {what} ({switch}={value}) at title+{offset}: {}", if done.is_ok() { "Done" } else { "not patched" });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_parse_inside_their_range_only() {
        let lod = LOADS[0].range;
        assert_eq!(parse_value("0.3", lod), Some(0.3));
        assert_eq!(parse_value(" 1 ", lod), Some(1.0));
        assert_eq!(parse_value("0", lod), None);
        assert_eq!(parse_value("1.5", lod), None);
        assert_eq!(parse_value("nan", lod), None);
        assert_eq!(parse_value("-1", LOADS[2].range), Some(-1.0));
        assert_eq!(parse_shadow_max("1024"), Some(1024));
        assert_eq!(parse_shadow_max("1000"), None);
        assert_eq!(parse_shadow_max("256"), None);
        assert_eq!(shadow_table(1024), [1024; 4]);
        assert_eq!(shadow_table(2048), [1536, 1280, 2048, 2048]);
    }

    /// Each place starts with the load it replaces, `vmovss xmm0, [rsi+disp32]`, the same length.
    #[test]
    fn each_place_is_a_settings_load_of_the_replacement_length() {
        for l in &LOADS {
            assert_eq!(&l.bytes[..4], &[0xc5, 0xfa, 0x10, 0x86], "{}", l.what);
            assert!(l.bytes.len() > LOAD_LEN);
        }
    }

    #[test]
    fn the_load_reads_our_slot() {
        let at = 0x1_4000_0000usize;
        let slot = at - 0x1000;
        let c = load_code(at, slot).unwrap();
        let disp = i32::from_le_bytes(c[4..8].try_into().unwrap());
        assert_eq!((at + LOAD_LEN) as i64 + i64::from(disp), slot as i64);
        assert_eq!(load_code(at, at + (3 << 30)), None);
    }
}
