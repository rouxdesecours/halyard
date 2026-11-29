//! (Halyard, `VICTORY_PLACED_BUFFERS`, on; `=0`: each a committed resource, as before) Small
//! buffers of the card's memory ([`crate::host::Host::uav_buffer`]) placed in shared heaps.
//!
//! Committed, such a buffer takes an allocation of 2 MiB of the card on an RX 9060 XT whatever
//! its size (AMD RMV trace). When the world loads, the copies of some 3,700 title buffers go to
//! the card (`VICTORY_CARD_BUFFERS_MIN_KB=64`), nearly all of 8 KiB or less: 704 MB asked for,
//! 7,942 MB at 2 MiB each, and the card's use rose by 8,924 MB in those seven seconds (the
//! world's render targets among them). With the hashes of those copies and the lists' indirect
//! arguments the card held 17.3 GB of a budget of 13.1, and the system moved descriptors, shader
//! code and scratch memory to the PC's.
//!
//! What a committed buffer gives is kept:
//! - the memory is resident and mapped before the buffer is handed out (waited for once, when its
//!   heap is made, not for every buffer);
//! - its bytes are zeroes: a new heap's are, and a range that held another buffer is zeroed on a
//!   copy queue of ours, and waited for, before it is handed out again;
//! - a range comes back when the last reference to its buffer goes (an object of ours the buffer
//!   holds says so), and rests [`super::REST`] before it is used again, as textures' pieces do.
//!
//! (`VICTORY_BUFFER_POOL=1`, off; after 0xkn0wh3r3's 95509b9 in trustno1-coder/VIctory-NVIDIA,
//! GPL-3.0, written here on these heaps) The same for upload and shared buffers, the PC's memory
//! the CPU maps ([`cpu_buffer`]). Each was made resident on the thread that asked for it: in a
//! played game of four minutes 27,000 such waits took 18.3 s, the longest 808 ms, most while a
//! scene loads its objects. A range used before is zeroed by the CPU.

use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::{GUID, HRESULT, IUnknown, Interface};

use super::{REST, now};

/// The placement alignment of a buffer.
const PAGE: u64 = 64 << 10;
/// Pages of a heap (64 MiB).
const HEAP_PAGES: u32 = 1024;
/// The largest buffer placed: past the card's 2 MiB allocations a committed one wastes little.
const MOST: u64 = 2 << 20;
/// Empty heaps kept for the next buffers.
const SPARE: usize = 1;

fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_PLACED_BUFFERS").is_none_or(|v| v != "0"))
}

/// `VICTORY_BUFFER_POOL=1`: upload and shared buffers are placed too ([`cpu_buffer`]).
fn cpu_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_BUFFER_POOL").is_some_and(|v| v == "1"))
}

/// What a heap's buffers are: the card's own; upload memory; the PC's memory shaders write.
const CARD: usize = 0;
pub(crate) const UPLOAD: usize = 1;
pub(crate) const SHARED: usize = 2;
/// The largest upload or shared buffer placed.
const CPU_MOST: u64 = 4 << 20;

/// A range of pages of a heap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Piece {
    kind: usize,
    heap: u64,
    start: u32,
    pages: u32,
}

struct Heap {
    heap: ID3D12Heap,
    id: u64,
    free: Free,
}

/// The free ranges of a heap (first page → pages), no two touching, and the pages below which
/// some buffer has lain: first fit hands out the lowest range, so everything from `fresh` on
/// still holds the zeroes the heap was made with.
struct Free {
    runs: BTreeMap<u32, u32>,
    fresh: u32,
}

impl Free {
    fn whole() -> Free {
        Free { runs: BTreeMap::from([(0, HEAP_PAGES)]), fresh: 0 }
    }

    fn is_whole(&self) -> bool {
        self.runs.get(&0) == Some(&HEAP_PAGES)
    }

    /// The lowest range of `pages`: its first page, and whether a buffer may have lain in it.
    fn take(&mut self, pages: u32) -> Option<(u32, bool)> {
        let (&start, &len) = self.runs.iter().find(|&(_, &len)| len >= pages)?;
        self.runs.remove(&start);
        if len > pages {
            self.runs.insert(start + pages, len - pages);
        }
        let used = start < self.fresh;
        self.fresh = self.fresh.max(start + pages);
        Some((start, used))
    }

    fn give(&mut self, start: u32, pages: u32) {
        let (mut start, mut end) = (start, start + pages);
        if let Some((&s, &l)) = self.runs.range(..start).next_back()
            && s + l == start
        {
            self.runs.remove(&s);
            start = s;
        }
        if let Some(l) = self.runs.remove(&end) {
            end += l;
        }
        self.runs.insert(start, end - start);
    }
}

struct Heaps {
    kind: usize,
    heaps: Vec<Heap>,
    next: u64,
    retry_at: u64,
    zero: Option<Zero>,
}

// SAFETY: D3D12 objects are free-threaded; used under the lock.
unsafe impl Send for Heaps {}

const fn heaps(kind: usize) -> Mutex<Heaps> {
    Mutex::new(Heaps { kind, heaps: Vec::new(), next: 0, retry_at: 0, zero: None })
}

static HEAPS: [Mutex<Heaps>; 3] = [heaps(CARD), heaps(UPLOAD), heaps(SHARED)];

/// Ranges given back, with when they are free again. A lock of its own, held for a push or a
/// drain only: buffers are let go of under all kinds of locks.
static RESTING: [Mutex<Vec<(u64, Piece)>>; 3] = [const { Mutex::new(Vec::new()) }; 3];

/// Buffers alive and their pages; since the start: buffers placed, ranges zeroed, microseconds
/// zeroing, heaps made, heaps given back. By kind.
static STATS: [[AtomicU64; 7]; 3] = [const { [const { AtomicU64::new(0) }; 7] }; 3];
const ALIVE: usize = 0;
const PAGES_ALIVE: usize = 1;
const MADE: usize = 2;
const ZEROED: usize = 3;
const ZERO_US: usize = 4;
const HEAPS_MADE: usize = 5;
const GIVEN_BACK: usize = 6;

fn lock<T>(m: &'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A copy queue of ours that zeroes ranges used before.
struct Zero {
    queue: ID3D12CommandQueue,
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    event: HANDLE,
    value: u64,
    /// [`MOST`] bytes of zeroes: a committed resource, never written.
    zeroes: ID3D12Resource,
}

impl Zero {
    fn new(device: &ID3D12Device) -> windows::core::Result<Zero> {
        // SAFETY: plain object creation.
        unsafe {
            let mut zeroes: Option<ID3D12Resource> = None;
            device.CreateCommittedResource(
                &D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
                D3D12_HEAP_FLAG_NONE,
                &desc(MOST),
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut zeroes,
            )?;
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_COPY)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_COPY, &allocator, None)?;
            list.Close()?;
            Ok(Zero {
                queue: device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_COPY, ..Default::default() })?,
                allocator,
                list,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
                event: CreateEventW(None, false, false, None)?,
                value: 0,
                zeroes: zeroes.ok_or_else(windows::core::Error::empty)?,
            })
        }
    }

    /// The first `bytes` of `buffer` (common) are zeroes when this returns.
    fn zero(&mut self, buffer: &ID3D12Resource, bytes: u64) -> windows::core::Result<()> {
        // SAFETY: the list's last run was waited for; `buffer` lives until this one was.
        unsafe {
            self.allocator.Reset()?;
            self.list.Reset(&self.allocator, None)?;
            self.list.CopyBufferRegion(buffer, 0, &self.zeroes, 0, bytes);
            self.list.Close()?;
            self.queue.ExecuteCommandLists(&[Some(self.list.cast()?)]);
            self.value += 1;
            self.queue.Signal(&self.fence, self.value)?;
            if self.fence.GetCompletedValue() < self.value {
                self.fence.SetEventOnCompletion(self.value, self.event)?;
                WaitForSingleObject(self.event, INFINITE);
            }
        }
        Ok(())
    }
}

fn desc(size: u64) -> D3D12_RESOURCE_DESC {
    D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: size,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    }
}

impl Heaps {
    /// Ranges that rested long enough are free; empty heaps past [`SPARE`] go.
    fn rested(&mut self, now: u64) {
        let mut free = Vec::new();
        lock(&RESTING[self.kind]).retain(|&(at, piece)| {
            if at <= now {
                free.push(piece);
            }
            at > now
        });
        if free.is_empty() {
            return;
        }
        for p in free {
            if let Some(h) = self.heaps.iter_mut().find(|h| h.id == p.heap) {
                h.free.give(p.start, p.pages);
            }
        }
        let mut spare = 0;
        self.heaps.retain(|h| {
            if !h.free.is_whole() {
                return true;
            }
            spare += 1;
            if spare > SPARE {
                STATS[self.kind][GIVEN_BACK].fetch_add(1, Ordering::Relaxed);
            }
            spare <= SPARE
        });
    }

    /// A range of `pages`, in the first heap that has one, else in a new heap; whether a buffer
    /// may have lain in it.
    fn take(&mut self, device: &ID3D12Device, pages: u32, now: u64) -> Option<(ID3D12Heap, Piece, bool)> {
        for h in &mut self.heaps {
            if let Some((start, used)) = h.free.take(pages) {
                return Some((h.heap.clone(), Piece { kind: self.kind, heap: h.id, start, pages }, used));
            }
        }
        if now < self.retry_at {
            return None;
        }
        let desc = D3D12_HEAP_DESC {
            SizeInBytes: PAGE * u64::from(HEAP_PAGES),
            // (As `Host::upload_buffer` and `Host::shared_buffer` have them.)
            Properties: match self.kind {
                UPLOAD => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() },
                SHARED => D3D12_HEAP_PROPERTIES {
                    Type: D3D12_HEAP_TYPE_CUSTOM,
                    CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_WRITE_BACK,
                    MemoryPoolPreference: D3D12_MEMORY_POOL_L0,
                    ..Default::default()
                },
                _ => D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() },
            },
            Alignment: 0,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS | crate::host::not_resident(),
        };
        let mut heap: Option<ID3D12Heap> = None;
        // SAFETY: plain creation.
        if let Err(e) = unsafe { device.CreateHeap(&desc, &mut heap) } {
            crate::residency::allocation_error(&e);
            tracing::warn!(error = %e, kind = self.kind, "no heap of small buffers");
        }
        let heap = heap.filter(|h| crate::host::resident(device, h).and_then(|()| crate::host::mapped(device)).is_ok());
        let Some(heap) = heap else {
            self.retry_at = now + 500;
            return None;
        };
        crate::host::name(&heap, || "small buffers (a heap of 64 MiB)".into());
        STATS[self.kind][HEAPS_MADE].fetch_add(1, Ordering::Relaxed);
        let id = self.next;
        self.next += 1;
        let mut free = Free::whole();
        let (start, used) = free.take(pages)?;
        self.heaps.push(Heap { heap: heap.clone(), id, free });
        Some((heap, Piece { kind: self.kind, heap: id, start, pages }, used))
    }
}

/// A buffer of the card's memory of `size` bytes that shaders may write, in the common state, its
/// bytes zeroes. `None`: not one to place, or it could not be (the caller commits it).
pub(crate) fn buffer(device: &ID3D12Device, size: u64) -> Option<ID3D12Resource> {
    let size = size.max(1);
    if !on() || size > MOST {
        return None;
    }
    let pages = size.div_ceil(PAGE) as u32;
    let mut heaps = lock(&HEAPS[CARD]);
    heaps.rested(now());
    let (heap, piece, used) = heaps.take(device, pages, now())?;
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: the range is no other buffer's; our out pointer.
    let result =
        unsafe { device.CreatePlacedResource(&heap, u64::from(piece.start) * PAGE, &desc(size), D3D12_RESOURCE_STATE_COMMON, None, &mut made) };
    let Some(made) = made.filter(|_| result.is_ok()) else {
        if let Some(h) = heaps.heaps.iter_mut().find(|h| h.id == piece.heap) {
            h.free.give(piece.start, piece.pages);
        }
        return None;
    };
    let zeroed = if used {
        let started = std::time::Instant::now();
        if heaps.zero.is_none() {
            heaps.zero = Zero::new(device).inspect_err(|e| tracing::warn!(error = %e, "no queue to zero small buffers")).ok();
        }
        let ok = heaps.zero.as_mut().is_some_and(|z| z.zero(&made, size).is_ok());
        STATS[CARD][ZEROED].fetch_add(1, Ordering::Relaxed);
        STATS[CARD][ZERO_US].fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
        ok
    } else {
        true
    };
    drop(heaps);
    STATS[CARD][ALIVE].fetch_add(1, Ordering::Relaxed);
    STATS[CARD][PAGES_ALIVE].fetch_add(u64::from(pages), Ordering::Relaxed);
    STATS[CARD][MADE].fetch_add(1, Ordering::Relaxed);
    // From here the range goes back by the cleanup object alone (at once, if it cannot be attached).
    if let Err(e) = give_back_with(&made, piece) {
        tracing::warn!(error = %e, size, "could not attach the cleanup of a small buffer");
        return None;
    }
    zeroed.then_some(made)
}

/// (`VICTORY_BUFFER_POOL=1`) An upload ([`UPLOAD`]) or shared ([`SHARED`]) buffer of `size` bytes,
/// mapped, its bytes zeroes, in the state `Host::upload_buffer` or `Host::shared_buffer` makes it
/// in. `None`: not one to place, or it could not be (the caller commits it).
pub(crate) fn cpu_buffer(device: &ID3D12Device, kind: usize, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
    let size = size.max(1);
    if !cpu_on() || size > CPU_MOST {
        return None;
    }
    cpu_buffer_in(&HEAPS[kind], device, kind, size)
}

fn cpu_buffer_in(heaps: &'static Mutex<Heaps>, device: &ID3D12Device, kind: usize, size: u64) -> Option<(ID3D12Resource, *mut u8)> {
    let pages = size.div_ceil(PAGE) as u32;
    let (heap, piece, used) = {
        let mut heaps = lock(heaps);
        heaps.rested(now());
        heaps.take(device, pages, now())?
    };
    let give = || lock(&RESTING[kind]).push((0, piece));
    let mut desc = desc(size);
    let state = if kind == UPLOAD {
        desc.Flags = D3D12_RESOURCE_FLAG_NONE;
        D3D12_RESOURCE_STATE_GENERIC_READ
    } else {
        D3D12_RESOURCE_STATE_COMMON
    };
    let mut made: Option<ID3D12Resource> = None;
    let mut data = std::ptr::null_mut();
    // SAFETY: the range is no other buffer's; our out pointers; a buffer of memory the CPU maps.
    let result = unsafe {
        device
            .CreatePlacedResource(&heap, u64::from(piece.start) * PAGE, &desc, state, None, &mut made)
            .and_then(|()| made.as_ref().ok_or_else(windows::core::Error::empty)?.Map(0, None, Some(&mut data)))
    };
    let Some(made) = made.filter(|_| result.is_ok() && !data.is_null()) else {
        give();
        return None;
    };
    if used {
        let started = std::time::Instant::now();
        // SAFETY: `size` mapped bytes of this buffer alone, which nothing has been told of yet.
        unsafe { data.cast::<u8>().write_bytes(0, size as usize) };
        STATS[kind][ZEROED].fetch_add(1, Ordering::Relaxed);
        STATS[kind][ZERO_US].fetch_add(started.elapsed().as_micros() as u64, Ordering::Relaxed);
    }
    STATS[kind][ALIVE].fetch_add(1, Ordering::Relaxed);
    STATS[kind][PAGES_ALIVE].fetch_add(u64::from(pages), Ordering::Relaxed);
    STATS[kind][MADE].fetch_add(1, Ordering::Relaxed);
    if let Err(e) = give_back_with(&made, piece) {
        tracing::warn!(error = %e, size, "could not attach the cleanup of a small buffer");
        return None;
    }
    Some((made, data.cast()))
}

/// For the memory line, of a kind (0 the card's, [`UPLOAD`], [`SHARED`]): heaps, buffers alive,
/// their pages' MB, buffers placed since the start, ranges zeroed, milliseconds zeroing, heaps
/// made and given back.
pub(crate) fn stats(kind: usize) -> [u64; 8] {
    let heaps = lock(&HEAPS[kind]).heaps.len() as u64;
    let s = |i: usize| STATS[kind][i].load(Ordering::Relaxed);
    [heaps, s(ALIVE), (s(PAGES_ALIVE) * PAGE) >> 20, s(MADE), s(ZEROED), s(ZERO_US) / 1000, s(HEAPS_MADE), s(GIVEN_BACK)]
}

/// The object a placed buffer holds: its last reference goes with the buffer.
#[repr(C)]
struct Reclaim {
    methods: *const [*const (); 3],
    references: AtomicU32,
    piece: Piece,
}

struct Methods([*const (); 3]);
// SAFETY: function addresses only.
unsafe impl Sync for Methods {}

static RECLAIM: Methods = Methods([query as *const (), add_ref as *const (), release as *const ()]);

unsafe extern "system" fn query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
    // SAFETY: COM's arguments.
    unsafe {
        if out.is_null() {
            return HRESULT(0x8000_4003_u32 as i32);
        }
        if iid.as_ref().is_some_and(|iid| *iid == IUnknown::IID) {
            add_ref(this);
            *out = this;
            return HRESULT(0);
        }
        *out = std::ptr::null_mut();
    }
    HRESULT(0x8000_4002_u32 as i32)
}

unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
    // SAFETY: one of ours, alive while a reference to it is.
    unsafe { (*this.cast::<Reclaim>()).references.fetch_add(1, Ordering::Relaxed) + 1 }
}

unsafe extern "system" fn release(this: *mut c_void) -> u32 {
    // SAFETY: as above; the last reference frees the box it was made as.
    unsafe {
        let left = (*this.cast::<Reclaim>()).references.fetch_sub(1, Ordering::AcqRel) - 1;
        if left == 0 {
            let gone = Box::from_raw(this.cast::<Reclaim>());
            let kind = gone.piece.kind;
            STATS[kind][ALIVE].fetch_sub(1, Ordering::Relaxed);
            STATS[kind][PAGES_ALIVE].fetch_sub(u64::from(gone.piece.pages), Ordering::Relaxed);
            lock(&RESTING[kind]).push((now() + REST, gone.piece));
        }
        left
    }
}

/// On failure our reference, dropped at the end, gives the range back.
fn give_back_with(buffer: &ID3D12Resource, piece: Piece) -> windows::core::Result<()> {
    const KEY: GUID = GUID::from_u128(0x2b7d1c64_93ae_4f0a_8c55_1e6a40d7f9b2);
    let made = Box::into_raw(Box::new(Reclaim { methods: &RECLAIM.0, references: AtomicU32::new(1), piece }));
    // SAFETY: a COM object of ours with one reference, which this takes and drops at the end; the
    // buffer takes its own.
    unsafe {
        let object = IUnknown::from_raw(made.cast());
        buffer.SetPrivateDataInterface(&KEY, &object)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_are_first_fit_joined_and_know_whether_they_were_used() {
        let mut free = Free::whole();
        assert_eq!(free.take(3), Some((0, false)));
        assert_eq!(free.take(2), Some((3, false)));
        assert_eq!(free.take(1), Some((5, false)));
        free.give(3, 2);
        assert_eq!(free.take(3), Some((6, false)), "the hole of 2 is too small; what follows was never used");
        assert_eq!(free.take(1), Some((3, true)), "a buffer lay there");
        free.give(3, 1);
        free.give(0, 3);
        assert_eq!(free.runs.get(&0), Some(&5), "joined with both neighbours");
        free.give(5, 1);
        free.give(6, 3);
        assert!(free.is_whole());
        assert_eq!(free.take(10), Some((0, true)), "partly used: to be zeroed");
        assert_eq!(free.take(HEAP_PAGES), None);
    }

    /// Upload and shared buffers placed in heaps: zeroes at first, apart from one another, read and
    /// written by the card, and zeroes again when a range is used a second time after its rest.
    #[test]
    fn cpu_buffers_are_mapped_apart_and_zeroes_again() {
        let Some(host) = crate::host::host() else {
            return; // no host GPU here
        };
        let device = &host.device;
        const SIZE: u64 = 100_000;
        let bytes = |data: *mut u8| unsafe { std::slice::from_raw_parts(data, SIZE as usize) };
        for kind in [UPLOAD, SHARED] {
            let (a, at_a) = cpu_buffer_in(&HEAPS[kind], device, kind, SIZE).unwrap();
            let (_b, at_b) = cpu_buffer_in(&HEAPS[kind], device, kind, SIZE).unwrap();
            assert!(bytes(at_a).iter().chain(bytes(at_b)).all(|&b| b == 0));
            // SAFETY: mapped buffers of SIZE bytes.
            unsafe {
                at_a.write_bytes(0x11, SIZE as usize);
                at_b.write_bytes(0x22, SIZE as usize);
            }
            assert!(bytes(at_a).iter().all(|&b| b == 0x11), "kind {kind}: the second lies apart");
            // The card copies the first into a shared one.
            let (to, at_to) = cpu_buffer_in(&HEAPS[SHARED], device, SHARED, SIZE).unwrap();
            let mut zero = Zero::new(device).unwrap();
            // SAFETY: the list is ours and waited for; the buffers live on.
            unsafe {
                zero.allocator.Reset().unwrap();
                zero.list.Reset(&zero.allocator, None).unwrap();
                zero.list.CopyBufferRegion(&to, 0, &a, 0, SIZE);
                zero.list.Close().unwrap();
                zero.queue.ExecuteCommandLists(&[Some(zero.list.cast().unwrap())]);
                zero.value += 1;
                zero.queue.Signal(&zero.fence, zero.value).unwrap();
                zero.fence.SetEventOnCompletion(zero.value, zero.event).unwrap();
                WaitForSingleObject(zero.event, INFINITE);
            }
            assert!(bytes(at_to).iter().all(|&b| b == 0x11), "kind {kind}: the card read it");
            drop(a);
            // Its rest over at once, for the test: the range is used again, as zeroes.
            for r in lock(&RESTING[kind]).iter_mut() {
                r.0 = 0;
            }
            let (_again, at_again) = cpu_buffer_in(&HEAPS[kind], device, kind, SIZE).unwrap();
            assert!(bytes(at_again).iter().all(|&b| b == 0), "kind {kind}: zeroes again");
            assert!(bytes(at_b).iter().all(|&b| b == 0x22), "kind {kind}: the other is untouched");
        }
    }

    /// On the host's card: a placed buffer is small, its range comes back after its rest, and a
    /// range written before reads as zeroes when handed out again.
    #[test]
    fn a_range_used_again_is_zeroes() {
        let Some(host) = crate::host::host() else {
            return; // no host GPU here
        };
        let device = &host.device;
        let mut heaps = Heaps { kind: CARD, heaps: Vec::new(), next: 1 << 40, retry_at: 0, zero: None };
        let (heap, piece, used) = heaps.take(device, 1, now()).unwrap();
        assert!(!used);
        let place = |heap: &ID3D12Heap, piece: Piece| {
            let mut made: Option<ID3D12Resource> = None;
            // SAFETY: a range of the heap that is this buffer's.
            unsafe { device.CreatePlacedResource(heap, u64::from(piece.start) * PAGE, &desc(PAGE), D3D12_RESOURCE_STATE_COMMON, None, &mut made) }
                .unwrap();
            made.unwrap()
        };
        let mut zero = Zero::new(device).unwrap();
        let (from, data) = host.shared_buffer(PAGE).unwrap();
        // SAFETY: a mapped buffer of PAGE bytes; the list's last run was waited for each time.
        let copy = |zero: &mut Zero, to: &ID3D12Resource, from: &ID3D12Resource| unsafe {
            zero.allocator.Reset().unwrap();
            zero.list.Reset(&zero.allocator, None).unwrap();
            zero.list.CopyBufferRegion(to, 0, from, 0, PAGE);
            zero.list.Close().unwrap();
            zero.queue.ExecuteCommandLists(&[Some(zero.list.cast().unwrap())]);
            zero.value += 1;
            zero.queue.Signal(&zero.fence, zero.value).unwrap();
            zero.fence.SetEventOnCompletion(zero.value, zero.event).unwrap();
            WaitForSingleObject(zero.event, INFINITE);
        };
        // SAFETY: as above.
        unsafe { data.write_bytes(0x5a, PAGE as usize) };
        let first = place(&heap, piece);
        copy(&mut zero, &first, &from);
        drop(first);
        heaps.heaps[0].free.give(piece.start, piece.pages);
        let (heap, again, used) = heaps.take(device, 1, now()).unwrap();
        assert_eq!((again, used), (piece, true));
        let second = place(&heap, again);
        zero.zero(&second, PAGE).unwrap();
        copy(&mut zero, &from, &second);
        // SAFETY: as above.
        let bytes = unsafe { std::slice::from_raw_parts(data, PAGE as usize) };
        assert!(bytes.iter().all(|&b| b == 0));
    }
}
