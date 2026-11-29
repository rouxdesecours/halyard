//! (Plan GPU, stage 1: `KLBF_GPU_DETILE=1`, off by default) Title textures
//! detiled by the card: the texture's memory goes up as it is (a plain copy
//! into an upload buffer, where the processor used to detile it element by
//! element), and a compute pass writes the rows the host texture is copied
//! from, into a buffer in the card's memory laid out as the staging buffer
//! was. The copies into the host texture are the same as before; only their
//! source changed.
//!
//! The addresses are those of `victory_formats::texture::Layout` (AMD's
//! address library, see there): a block's offset, plus the offsets inside a
//! block of the column and of the row, whose tables go up beside the bytes.
//! Every thin tiled layout without pipe or bank XOR is covered that way
//! (`SW_256B_*`, `SW_4KB_*`, `SW_64KB_*`, `S` and `D`, every element size,
//! mip tails, array slices). Linear, thick 3D, levels on demand and partial
//! uploads (`VICTORY_PARTIAL_DELTA`) stay on the processor, as before.
//!
//! When: a staging buffer is filled at a submission (or by the uploads ahead);
//! its pass is noted ([`note`]), and the submission runs the passes noted so
//! far on the host's queue ahead of its lists ([`flush`]); the uploads ahead
//! make their copy queue wait for them. The idea of the pass (a detiling
//! shader per upload, from the title's bytes as they are) is Xenia's
//! (`texture_load_*` shaders, BSD); the shader here is our own.

use std::sync::{Mutex, OnceLock};

use victory_formats::texture::{Dimension, Layout, Swizzle};
use windows::Win32::Graphics::Direct3D12::*;

/// Whether it is on (`KLBF_GPU_DETILE=1`, also read as
/// `VICTORY_GPU_DETILE=1`; off by default).
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::klbf_one("KLBF_GPU_DETILE"))
}

const SOURCE: &str = r#"
#define RS "RootConstants(num32BitConstants=14, b0), SRV(t0), UAV(u0)"
cbuffer Part : register(b0) {
    uint width; uint height; uint element; uint out_at; uint pitch; uint base; uint tail_x; uint tail_y;
    uint block_w; uint block_h; uint block_log2; uint blocks_per_row; uint table_x; uint table_y;
};
ByteAddressBuffer tiled : register(t0);
RWByteAddressBuffer rows : register(u0);
uint address(uint x, uint y) {
    x += tail_x;
    y += tail_y;
    uint row = (((y / block_h) * blocks_per_row) << block_log2) + tiled.Load(table_y + (y % block_h) * 4u);
    uint column = ((x / block_w) << block_log2) + tiled.Load(table_x + (x % block_w) * 4u);
    return base + row + column;
}
[RootSignature(RS)]
[numthreads(64, 1, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint words = (width * element + 3u) / 4u;
    if (id.x >= words || id.y >= height) return;
    uint at = id.x * 4u;
    uint word = 0u;
    if (element >= 4u) {
        word = tiled.Load(address(at / element, id.y) + at % element);
    } else {
        for (uint k = 0u; k < 4u; k += element) {
            uint x = (at + k) / element;
            if (x < width) {
                uint a = address(x, id.y);
                uint bits = (tiled.Load(a & ~3u) >> ((a & 3u) * 8u)) & ((1u << (element * 8u)) - 1u);
                word |= bits << (k * 8u);
            }
        }
    }
    rows.Store(out_at + id.y * pitch + at, word);
}
"#;

const CONSTANTS: usize = 14;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}

fn pass() -> Option<&'static Pass> {
    static PASS: OnceLock<Option<Pass>> = OnceLock::new();
    PASS.get_or_init(|| {
        let host = crate::host::host()?;
        let code = match crate::host::compile(SOURCE, windows::core::s!("main"), windows::core::s!("cs_5_1")) {
            Ok(code) => code,
            Err(e) => {
                tracing::warn!(error = %e, "the card's detiling pass did not compile: textures are detiled by the processor");
                return None;
            }
        };
        // SAFETY: the code lives through the calls; the root signature is
        // inside it.
        unsafe {
            let root: ID3D12RootSignature = host.device.CreateRootSignature(0, &code).ok()?;
            let pso: ID3D12PipelineState = host
                .device
                .CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
                    pRootSignature: std::mem::transmute_copy(&root),
                    CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
                    ..Default::default()
                })
                .ok()?;
            Some(Pass { root, pso })
        }
    })
    .as_ref()
}

/// Whether the card detiles `layout` (see the module's notes).
pub(crate) fn covers(layout: &Layout) -> bool {
    layout.desc.dimension != Dimension::Tex3d
        && layout.desc.swizzle != Swizzle::LINEAR
        && layout.desc.samples == 1
        && layout.size < 1 << 31
        && layout.block_tables().is_some()
}

/// Where the block tables go in the buffer of a texture `read` bytes long.
fn tables_at(read: usize) -> usize {
    read.next_multiple_of(256)
}

/// The upload buffer a texture's bytes go up in, as they are, the block
/// tables behind them.
pub(crate) struct Raw {
    buffer: ID3D12Resource,
    /// Where in `buffer` it begins, and its mapping there.
    base: u64,
    data: *mut u8,
    read: usize,
    /// The pieces of the pools it and the buffer the pass writes lie in
    /// (`None`: buffers of their own), back in the pools when it goes.
    _pieces: (Option<crate::pool::StagingPiece>, Option<crate::pool::DetiledPiece>),
}

/// A [`Raw`] for `read` bytes of `layout`'s memory, and the buffer in the
/// card's memory its pass writes (`bytes` long: the staging buffer's
/// footprints) with where in it they begin, if the card covers it and both
/// can be had. Pieces of the staging pools when they are on, as the
/// processor's staging buffers are.
pub(crate) fn make(host: &crate::host::Host, layout: &Layout, read: usize, bytes: u64) -> Option<(Raw, ID3D12Resource, u64)> {
    if !covers(layout) {
        return None;
    }
    pass()?;
    let (x, y) = layout.block_tables()?;
    let at = tables_at(read);
    let size = (at + 4 * (x.len() + y.len())) as u64;
    let (raw_piece, buffer, base, data) = match crate::pool::staging(host, size) {
        Some((piece, buffer, base, data)) => (Some(piece), buffer, base, data),
        None => {
            let (buffer, data) = host.upload_buffer(size)?;
            (None, buffer, 0, data)
        }
    };
    // (The last row's last word may run past the footprints.)
    let bytes = bytes.next_multiple_of(256) + 256;
    let (linear_piece, linear, linear_base) = match crate::pool::detiled(host, bytes) {
        Some((piece, linear, at)) => (Some(piece), linear, at),
        None => {
            let linear = host.uav_buffer(bytes)?;
            crate::host::name(&linear, || format!("detiled by the card, {bytes} bytes"));
            (None, linear, 0)
        }
    };
    // SAFETY: the mapping holds the tables after `at`.
    unsafe {
        let tables = data.add(at).cast::<u32>();
        std::ptr::copy_nonoverlapping(x.as_ptr(), tables, x.len());
        std::ptr::copy_nonoverlapping(y.as_ptr(), tables.add(x.len()), y.len());
    }
    Some((Raw { buffer, base, data, read, _pieces: (raw_piece, linear_piece) }, linear, linear_base))
}

/// One subresource to detile: its level and array slice, where its rows go
/// in the buffer and how far apart.
pub(crate) struct Part {
    pub(crate) mip: u32,
    pub(crate) slice: u32,
    pub(crate) offset: u64,
    pub(crate) pitch: u32,
}

/// The passes of one texture: what they read and write (held until they have
/// run), from where in them, and their constants.
struct Due {
    raw: (ID3D12Resource, u64),
    linear: (ID3D12Resource, u64),
    parts: Vec<[u32; CONSTANTS]>,
}

// SAFETY: the resources are free-threaded; only the flush records them.
unsafe impl Send for Due {}

fn constants(layout: &Layout, read: usize, part: &Part) -> Option<[u32; CONSTANTS]> {
    let m = layout.mips.get(part.mip as usize)?;
    let (x, _) = layout.block_tables()?;
    let [block_w, block_h, _] = layout.block;
    let base = u64::from(part.slice) * layout.slice_size + m.offset;
    let tail = m.tail.map_or((0, 0), |t| (t.x, t.y));
    let table = tables_at(read) as u32;
    Some([
        m.width,
        m.height,
        layout.desc.element_bytes,
        u32::try_from(part.offset).ok()?,
        part.pitch,
        u32::try_from(base).ok()?,
        tail.0,
        tail.1,
        block_w,
        block_h,
        layout.alignment.trailing_zeros(),
        m.pitch / block_w,
        table,
        table + 4 * x.len() as u32,
    ])
}

static DUE: Mutex<Vec<Due>> = Mutex::new(Vec::new());

/// Since the start: textures detiled by the card, their parts, the bytes that
/// went up as they were (a log line at the first and every 5,000th).
static STATS: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// Puts `tiled` (the texture's memory, `raw.read` bytes) in `raw` as it is,
/// and notes the passes that write `parts` of `linear` from it for the next
/// [`flush`]. False if a part cannot be detiled here (nothing is noted).
pub(crate) fn note(raw: &Raw, linear: (&ID3D12Resource, u64), layout: &Layout, tiled: &[u8], parts: &[Part]) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    let Some(parts) = parts.iter().map(|p| constants(layout, raw.read, p)).collect::<Option<Vec<_>>>() else {
        return false;
    };
    let n = tiled.len().min(raw.read);
    // SAFETY: the mapping holds `read` bytes from its start.
    unsafe { std::ptr::copy_nonoverlapping(tiled.as_ptr(), raw.data, n) };
    let count = STATS[0].fetch_add(1, Relaxed) + 1;
    let all = STATS[1].fetch_add(parts.len() as u64, Relaxed) + parts.len() as u64;
    let bytes = STATS[2].fetch_add(n as u64, Relaxed) + n as u64;
    if count == 1 || count.is_multiple_of(5000) {
        tracing::info!("textures detiled by the card (KLBF_GPU_DETILE=1) since the start: {count}, {all} parts, {} MB", bytes >> 20);
    }
    DUE.lock().unwrap_or_else(|e| e.into_inner()).push(Due { raw: (raw.buffer.clone(), raw.base), linear: (linear.0.clone(), linear.1), parts });
    true
}

/// Records the passes of `due` into `list`, an open list of a queue that
/// runs compute work.
///
/// # Safety
/// The resources live until the list has run.
unsafe fn record(list: &ID3D12GraphicsCommandList, pass: &Pass, due: &[Due]) {
    // SAFETY: the caller's; the compute state is set whole here.
    unsafe {
        list.SetComputeRootSignature(&pass.root);
        list.SetPipelineState(&pass.pso);
        for d in due {
            list.SetComputeRootShaderResourceView(1, d.raw.0.GetGPUVirtualAddress() + d.raw.1);
            list.SetComputeRootUnorderedAccessView(2, d.linear.0.GetGPUVirtualAddress() + d.linear.1);
            for c in &d.parts {
                list.SetComputeRoot32BitConstants(0, CONSTANTS as u32, c.as_ptr().cast(), 0);
                let words = (c[0] * c[2]).div_ceil(4);
                list.Dispatch(words.div_ceil(64), c[1], 1);
            }
        }
    }
}

/// Lists the passes run from, in turns, and what each one's last run held.
struct Ring {
    slots: Vec<(ID3D12CommandAllocator, ID3D12GraphicsCommandList, u64, Vec<Due>)>,
    fence: ID3D12Fence,
    value: u64,
}

// SAFETY: used under its lock only.
unsafe impl Send for Ring {}

static RING: Mutex<Option<Ring>> = Mutex::new(None);

fn ring(device: &ID3D12Device) -> windows::core::Result<Ring> {
    let mut slots = Vec::new();
    for _ in 0..4 {
        // SAFETY: plain object creation.
        unsafe {
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
            list.Close()?;
            slots.push((allocator, list, 0, Vec::new()));
        }
    }
    // SAFETY: plain object creation.
    let fence = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE)? };
    Ok(Ring { slots, fence, value: 0 })
}

/// Runs the passes noted so far on the host's queue, ahead of what is given
/// to it next; with `behind`, that queue waits for them too (and for every
/// earlier one).
pub(crate) fn flush(behind: Option<&ID3D12CommandQueue>) {
    if !on() {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let mut ring = RING.lock().unwrap_or_else(|e| e.into_inner());
    let due = std::mem::take(&mut *DUE.lock().unwrap_or_else(|e| e.into_inner()));
    if !due.is_empty() {
        if ring.is_none() {
            match ring_of(&host.device) {
                Some(made) => *ring = Some(made),
                None => return,
            }
        }
        if let (Some(r), Some(pass)) = (ring.as_mut(), pass())
            && let Err(e) = run(host, r, pass, due)
        {
            tracing::warn!(error = %e, "the card's detiling pass did not run");
        }
    }
    if let (Some(queue), Some(r)) = (behind, ring.as_ref())
        && r.value != 0
    {
        // SAFETY: our fence; a live queue.
        let _ = unsafe { queue.Wait(&r.fence, r.value) };
    }
}

fn ring_of(device: &ID3D12Device) -> Option<Ring> {
    ring(device).map_err(|e| tracing::warn!(error = %e, "no list for the card's detiling pass")).ok()
}

fn run(host: &crate::host::Host, r: &mut Ring, pass: &Pass, due: Vec<Due>) -> windows::core::Result<()> {
    r.value += 1;
    let n = r.slots.len();
    let (allocator, list, ran_as, held) = &mut r.slots[(r.value % n as u64) as usize];
    // SAFETY: our fence, our objects; the slot's last run is waited for
    // before its allocator is reset; what the passes name is held with it.
    unsafe {
        if r.fence.GetCompletedValue() < *ran_as {
            // (Without an event: this waits.)
            r.fence.SetEventOnCompletion(*ran_as, windows::Win32::Foundation::HANDLE::default())?;
        }
        allocator.Reset()?;
        list.Reset(&*allocator, None)?;
        record(list, pass, &due);
        list.Close()?;
        use windows::core::Interface;
        host.queue().ExecuteCommandLists(&[Some(list.cast()?)]);
        host.queue().Signal(&r.fence, r.value)?;
    }
    *ran_as = r.value;
    *held = due;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use victory_formats::texture::Desc;

    /// The card's detiling writes, byte for byte, the rows the processor's
    /// writes, for every covered mode and element size, odd sizes, mip tails
    /// and array slices.
    #[test]
    fn the_card_detiles_as_the_processor_does() {
        let Some(host) = crate::host::host() else {
            eprintln!("no graphics device; skipped");
            return;
        };
        let Some(pass) = pass() else { panic!("the detiling pass did not compile") };
        let modes = [
            Swizzle::SW_256B_S,
            Swizzle::SW_256B_D,
            Swizzle::SW_4KB_S,
            Swizzle::SW_4KB_D,
            Swizzle::SW_64KB_S,
            Swizzle::SW_64KB_D,
        ];
        // (element bytes, texels per element side)
        let elements = [(1, 1), (2, 1), (4, 1), (8, 1), (16, 1), (8, 4), (16, 4)];
        // (width, height, mips, slices)
        let sizes = [(37, 23, 6, 1), (256, 128, 9, 3), (1, 1, 1, 1), (300, 5, 1, 2)];
        let mut cases = 0;
        for swizzle in modes {
            for (element_bytes, block) in elements {
                for (width, height, mips, depth) in sizes {
                    let desc = Desc {
                        dimension: Dimension::Tex2d,
                        width,
                        height,
                        depth,
                        mips: mips.min(32 - width.max(height).leading_zeros()),
                        element_bytes,
                        block,
                        samples: 1,
                        swizzle,
                    };
                    let layout = Layout::new(&desc).unwrap();
                    assert!(covers(&layout), "{desc:?}");
                    let (x, y) = layout.block_tables().unwrap();
                    assert_eq!((x.len(), y.len()), (layout.block[0] as usize, layout.block[1] as usize));
                    check(host, pass, &layout);
                    cases += 1;
                }
            }
        }
        eprintln!("the card detiled {cases} layouts as the processor does");
    }

    fn check(host: &crate::host::Host, pass: &Pass, layout: &Layout) {
        let read = layout.size as usize;
        let tiled: Vec<u8> = (0..read).map(|i| (i * 131 + i / 251 + 7) as u8).collect();
        let mut parts = Vec::new();
        let mut offset = 0u64;
        for slice in 0..layout.slices {
            for mip in 0..layout.desc.mips {
                let m = &layout.mips[mip as usize];
                let pitch = (m.width * layout.desc.element_bytes).next_multiple_of(256);
                parts.push(Part { mip, slice, offset, pitch });
                offset = (offset + u64::from(pitch) * u64::from(m.height)).next_multiple_of(512);
            }
        }
        let mut expected = vec![0u8; offset as usize];
        for p in &parts {
            let rows = layout.mips[p.mip as usize].height as usize;
            let linear = &mut expected[p.offset as usize..][..p.pitch as usize * rows];
            layout.detile(&tiled, p.mip, p.slice, linear, p.pitch as usize, p.pitch as usize * rows).unwrap();
        }
        let (raw, linear, at) = make(host, layout, read, offset).unwrap();
        assert!(note(&raw, (&linear, at), layout, &tiled, &parts));
        let due = std::mem::take(&mut *DUE.lock().unwrap());
        let back = host.read_back_buffer(offset).unwrap();
        // SAFETY: our own objects, waited for before they go; the mapping
        // spans the buffer.
        unsafe {
            let device = &host.device;
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT).unwrap();
            let list: ID3D12GraphicsCommandList =
                device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None).unwrap();
            record(&list, pass, &due);
            list.ResourceBarrier(&[crate::host::transition(
                &linear,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )]);
            list.CopyBufferRegion(&back, 0, &linear, at, offset);
            list.Close().unwrap();
            let fence: ID3D12Fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).unwrap();
            use windows::core::Interface;
            host.queue().ExecuteCommandLists(&[Some(list.cast().unwrap())]);
            host.queue().Signal(&fence, 1).unwrap();
            fence.SetEventOnCompletion(1, windows::Win32::Foundation::HANDLE::default()).unwrap();
            let mut data = std::ptr::null_mut();
            back.Map(0, None, Some(&mut data)).unwrap();
            let seen = std::slice::from_raw_parts(data.cast::<u8>(), offset as usize);
            for p in &parts {
                let m = &layout.mips[p.mip as usize];
                let bytes = (m.width * layout.desc.element_bytes) as usize;
                for row in 0..m.height as usize {
                    let at = p.offset as usize + row * p.pitch as usize;
                    assert!(
                        seen[at..at + bytes] == expected[at..at + bytes],
                        "{:?} level {} slice {} row {row}",
                        layout.desc,
                        p.mip,
                        p.slice
                    );
                }
            }
            back.Unmap(0, None);
        }
    }
}
