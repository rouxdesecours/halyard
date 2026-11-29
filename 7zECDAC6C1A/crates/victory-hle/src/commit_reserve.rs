//! Halyard: a reserve of committed memory that keeps Windows' page file
//! growing ahead of the title (`VICTORY_COMMIT_RESERVE_GB`).
//!
//! On a PC with less RAM than the title and the layer need (16 GB here,
//! against 37 to 45 GB committed in a street), the commit limit is RAM plus
//! a page file Windows sizes itself. It grows the page file when a commit
//! from user mode would not fit, and the thread asking waits for it; but the
//! driver's allocations (a command allocator's memory, made through the
//! kernel) simply fail when they do not fit: run 1126_202858 ended there
//! (`E_OUTOFMEMORY` making a host list) with the page file never grown.
//!
//! So a thread of ours keeps a block of committed, never touched memory (no
//! RAM, only commit): committing it is a user-mode commit, which makes
//! Windows grow the page file while there is still room; when what is left to
//! commit runs low, the block is let go at once (room for whoever needs it)
//! and committed again, which grows the page file again. Unset, it is on with
//! 4 GB when the PC has less than 40 GB of RAM; `0` turns it off.

#[cfg(windows)]
mod imp {
    use std::time::Duration;
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc, VirtualFree};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    const GIB: u64 = 1 << 30;

    /// The PC's RAM, its commit limit and what is left to commit, in bytes.
    fn memory() -> Option<(u64, u64, u64)> {
        // SAFETY: plain data the call fills in.
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: a sized structure.
        (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then_some((m.ullTotalPhys, m.ullTotalPageFile, m.ullAvailPageFile))
    }

    /// The reserve's size in bytes, 0 for none.
    pub(super) fn size() -> u64 {
        match std::env::var("VICTORY_COMMIT_RESERVE_GB").ok().and_then(|v| v.trim().parse::<f64>().ok()) {
            Some(gb) if gb > 0.0 => (gb * GIB as f64) as u64,
            Some(_) => 0,
            None => match memory() {
                Some((ram, _, _)) if ram < 40 * GIB => 4 * GIB,
                _ => 0,
            },
        }
    }

    /// Commits `bytes` of fresh memory; its address, or 0.
    fn commit(bytes: u64) -> usize {
        // SAFETY: a fresh allocation of our own, never touched.
        unsafe { VirtualAlloc(std::ptr::null(), bytes as usize, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) as usize }
    }

    fn release(at: usize) {
        // SAFETY: a block `commit` made and nothing else knows of.
        unsafe { VirtualFree(at as *mut _, 0, MEM_RELEASE) };
    }

    /// Whether `left` (bytes still to commit) is low enough to let the
    /// reserve go: under half of it, or under 1.5 GB.
    pub(super) fn low(left: u64, reserve: u64) -> bool {
        left < (reserve / 2).max(GIB + GIB / 2)
    }

    pub(super) fn start() {
        let bytes = size();
        if bytes == 0 {
            return;
        }
        let spawned = std::thread::Builder::new().name("commit reserve".into()).spawn(move || {
            let mut held = commit(bytes);
            let (mut lets, mut fails) = (0u64, 0u64);
            if let Some((ram, limit, left)) = memory() {
                tracing::info!(
                    reserve_mb = bytes >> 20,
                    held = held != 0,
                    ram_mb = ram >> 20,
                    limit_mb = limit >> 20,
                    left_mb = left >> 20,
                    "a reserve of committed memory keeps the page file growing ahead (VICTORY_COMMIT_RESERVE_GB=0: none)"
                );
            }
            loop {
                std::thread::sleep(Duration::from_millis(100));
                let Some((_, limit, left)) = memory() else { continue };
                if held == 0 {
                    held = commit(bytes);
                    if held == 0 {
                        std::thread::sleep(Duration::from_millis(400));
                    }
                    continue;
                }
                if !low(left, bytes) {
                    continue;
                }
                // A second block first: it does not fit in what is left, so
                // Windows grows the page file by at least the difference
                // (this thread waits for it); then the first block goes, and
                // what is left is at least the reserve again.
                let grown = commit(bytes);
                release(held);
                held = grown;
                if grown != 0 {
                    lets += 1;
                    if lets.is_power_of_two() {
                        tracing::info!(times = lets, limit_mb = limit >> 20, left_mb = left >> 20, "commit reserve renewed: the page file grew ahead of the title");
                    }
                } else {
                    // Windows could not grow it (at its largest, or no room
                    // on its disk): the reserve's room is given back as it
                    // is, and it is made again when there is room.
                    fails += 1;
                    if fails.is_power_of_two() {
                        tracing::warn!(times = fails, limit_mb = limit >> 20, left_mb = left >> 20, "commit reserve let go without the page file growing: it may be at its largest");
                    }
                    std::thread::sleep(Duration::from_millis(400));
                }
            }
        });
        if let Err(e) = spawned {
            tracing::warn!(error = %e, "no commit reserve thread");
        }
    }
}

/// Starts the reserve's thread (once, before the title runs).
pub fn start() {
    #[cfg(windows)]
    imp::start();
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn the_reserve_goes_when_room_is_low() {
        const GIB: u64 = 1 << 30;
        assert!(super::imp::low(GIB, 4 * GIB));
        assert!(super::imp::low(GIB + GIB / 2, 4 * GIB));
        assert!(!super::imp::low(3 * GIB, 4 * GIB));
        assert!(super::imp::low(3 * GIB, 8 * GIB));
    }
}
