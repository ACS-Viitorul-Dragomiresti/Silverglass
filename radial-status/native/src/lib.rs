//! Native RadialStatus hook for Discord Phoenix / Sunbird.
//!
//! The renderer and style-layout discovery are based on PhoeCord's GPL-3.0
//! RadialStatus implementation. This plugin uses Sunbird's own native API,
//! managed hook lifecycle, and per-build code index. It does not install a
//! second loader or LD_PRELOAD shim; the ABI is restricted to Sunbird v1.
//! second loader or LD_PRELOAD shim.

#![allow(clippy::missing_safety_doc)]

#[allow(dead_code)]
mod style;

use std::{
    borrow::Cow,
    ffi::c_void,
    panic::AssertUnwindSafe,
    ptr,
    sync::{
        Mutex, OnceLock, PoisonError,
        atomic::{AtomicPtr, Ordering},
    },
};

use phoenix_hook::image::Image as PhoenixImage;
use phoecord_sigs::{
    image::{
        BuildId as PhoeCordBuildId, DataHits, Format as PhoeCordFormat,
        Image as PhoeCordImage, Segment as PhoeCordSegment,
    },
    index::{Index, Isa, Parts, PARTS_VERSION},
    locate::{gpui::gpui, gpui_layout::gpui_layouts},
    table::elements::{avatar_layout, status_dot_metrics},
};

// Sunbird's stable v1 native API prefix, matching its shader-background plugin.
type LogFn = unsafe extern "C" fn(context: usize, level: u32, text: *const u8, len: usize);
type HookFn = unsafe extern "C" fn(
    context: usize,
    target: *mut c_void,
    detour: *mut c_void,
    original: *mut *mut c_void,
) -> i32;
type UnhookFn = unsafe extern "C" fn(context: usize, target: *mut c_void) -> i32;
type ReplyFn = unsafe extern "C" fn(slot: *mut c_void, bytes: *const u8, len: usize);
type QueryFn = unsafe extern "C" fn(
    context: usize,
    what: *const u8,
    len: usize,
    reply: ReplyFn,
    slot: *mut c_void,
) -> i32;
type DrawCallback = unsafe extern "C" fn(renderer: usize, entering: i32);
type ObserveDrawFn = unsafe extern "C" fn(context: usize, callback: Option<DrawCallback>) -> i32;
type RedrawFn = unsafe extern "C" fn(context: usize);
type IndexFn = unsafe extern "C" fn(context: usize) -> *const c_void;

#[repr(C)]
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct Api {
    version: u32,
    context: usize,
    log: LogFn,
    hook: HookFn,
    unhook: UnhookFn,
    query: QueryFn,
    observe_draw: ObserveDrawFn,
    redraw: RedrawFn,
    index: IndexFn,
}

const API_VERSION: u32 = 1;
const DIV_SLOT_BYTES: usize = 0x90;
const ANY_WORDS: usize = 4;
const NO_STATUS: u8 = 0xff;
const SIDES: [u16; 16] = [16, 20, 24, 32, 40, 44, 48, 56, 72, 80, 96, 120, 152, 30, 60, 100];

#[repr(C, align(16))]
struct DivSlot([u8; DIV_SLOT_BYTES]);

#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct AnySlot([usize; ANY_WORDS]);

type Two = unsafe extern "C-unwind" fn(usize, usize);
type One = unsafe extern "C-unwind" fn(usize) -> usize;
type Render = unsafe extern "C-unwind" fn(usize, usize, usize, usize) -> usize;
type DotMetrics = unsafe extern "C-unwind" fn(*mut f32, u8, u8, u8) -> *mut f32;

#[derive(Clone, Copy)]
struct Config {
    avatar_at: usize,
    avatar_len: usize,
    size_at: usize,
    status_at: usize,
    children_at: usize,
    caller_loc: usize,
    div_new: usize,
    div_style_mut: usize,
    div_push_any: usize,
    div_into_any: usize,
}

#[derive(Clone, Copy)]
enum CellKind {
    RefCell,
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Online,
    Idle,
    DoNotDisturb,
    Offline,
    Streaming,
}

impl Tone {
    fn from_status(status: u8) -> Option<Self> {
        match status {
            0 => Some(Self::Online),
            1 => Some(Self::Idle),
            2 => Some(Self::DoNotDisturb),
            3 => Some(Self::Offline),
            4 => Some(Self::Streaming),
            _ => None,
        }
    }

    fn rgb(self) -> u32 {
        match self {
            Self::Online => 0x23a55a,
            Self::Idle => 0xf0b232,
            Self::DoNotDisturb => 0xf23f43,
            Self::Offline => 0x80848e,
            Self::Streaming => 0x593695,
        }
    }
}

#[derive(Clone, Copy)]
struct AvatarRead {
    avatar: usize,
    side: u16,
    size_index: u8,
    status: u8,
    tone: Tone,
}

static API: OnceLock<Api> = OnceLock::new();
static CONFIG: OnceLock<Config> = OnceLock::new();
static HOOKED: Mutex<Vec<usize>> = Mutex::new(Vec::new());
static ORIGINALS: [AtomicPtr<c_void>; 4] = [
    AtomicPtr::new(ptr::null_mut()),
    AtomicPtr::new(ptr::null_mut()),
    AtomicPtr::new(ptr::null_mut()),
    AtomicPtr::new(ptr::null_mut()),
];
static ORIGINAL_DOT: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

fn log(level: u32, message: &str) {
    if let Some(api) = API.get() {
        // SAFETY: Sunbird copies the text during this call.
        unsafe { (api.log)(api.context, level, message.as_ptr(), message.len()) };
    }
}

fn read_memory(address: usize, out: &mut [u8]) -> bool {
    if address == 0 || out.is_empty() {
        return false;
    }
    let local = libc::iovec {
        iov_base: out.as_mut_ptr().cast(),
        iov_len: out.len(),
    };
    let remote = libc::iovec {
        iov_base: address as *mut c_void,
        iov_len: out.len(),
    };
    // SAFETY: process_vm_readv validates the remote mapping and returns a short count on failure.
    unsafe { libc::process_vm_readv(libc::getpid(), &local, 1, &remote, 1, 0) == out.len() as isize }
}

fn write_memory(address: usize, bytes: &[u8]) -> bool {
    if address == 0 || bytes.is_empty() {
        return false;
    }
    let local = libc::iovec {
        iov_base: bytes.as_ptr().cast_mut().cast(),
        iov_len: bytes.len(),
    };
    let remote = libc::iovec {
        iov_base: address as *mut c_void,
        iov_len: bytes.len(),
    };
    // SAFETY: process_vm_writev validates the remote mapping and returns a short count on failure.
    unsafe { libc::process_vm_writev(libc::getpid(), &local, 1, &remote, 1, 0) == bytes.len() as isize }
}

fn read_word(address: usize) -> Option<usize> {
    let mut bytes = [0u8; 8];
    read_memory(address, &mut bytes).then(|| usize::from_ne_bytes(bytes))
}

fn read_byte(address: usize) -> Option<u8> {
    let mut byte = [0u8; 1];
    read_memory(address, &mut byte).then_some(byte[0])
}

fn write_byte(address: usize, value: u8) -> bool {
    write_memory(address, &[value])
}

fn read_avatar(state: usize, kind: CellKind, config: Config) -> Option<AvatarRead> {
    let cell = read_word(state)?;
    if cell == 0 {
        return None;
    }
    let avatar = match kind {
        CellKind::RefCell => {
            // A non-zero RefCell borrow flag means another renderer owns this cell.
            if read_word(cell)? != 0 {
                return None;
            }
            cell.checked_add(config.avatar_at)?
        }
        CellKind::Plain => cell,
    };
    if read_word(avatar)? == usize::MAX - 1 {
        return None;
    }
    if config.size_at >= config.avatar_len || config.status_at >= config.avatar_len {
        return None;
    }
    let size_index = read_byte(avatar.checked_add(config.size_at)?)?;
    let side = *SIDES.get(usize::from(size_index))?;
    let status = read_byte(avatar.checked_add(config.status_at)?)?;
    let tone = Tone::from_status(status)?;
    Some(AvatarRead { avatar, side, size_index, status, tone })
}

fn ring_width(side: u16) -> f32 {
    if side >= 32 { 2.0 } else { 1.5 }
}

fn ring_gap(side: u16) -> f32 {
    if side >= 80 { 3.0 } else { 2.0 }
}

fn inset_size(side: u16) -> Option<u8> {
    let target = f32::from(side) - 2.0 * (ring_width(side) + ring_gap(side));
    SIDES
        .iter()
        .enumerate()
        .filter(|&(_, &candidate)| {
            let candidate = f32::from(candidate);
            candidate < f32::from(side) && candidate >= target - 4.0 && candidate <= target + 2.0
        })
        .max_by_key(|&(_, &candidate)| candidate)
        .and_then(|(index, _)| u8::try_from(index).ok())
}

fn inset_padding(side: u16, inset_index: Option<u8>) -> f32 {
    inset_index
        .and_then(|index| SIDES.get(usize::from(index)).copied())
        .map_or(0.0, |inset_side| (f32::from(side) - f32::from(inset_side)) / 2.0)
}

fn add_ring(out: usize, side: u16, tone: Tone, pad: f32, config: Config) -> bool {
    if out == 0 {
        return false;
    }

    let mut original = AnySlot([0; ANY_WORDS]);
    // SAFETY: out is the render's just-written AnyElement slot.
    if !read_memory(out, unsafe {
        std::slice::from_raw_parts_mut(original.0.as_mut_ptr().cast::<u8>(), std::mem::size_of::<AnySlot>())
    }) {
        return false;
    }
    if original.0[0] == 0 || original.0[1] == 0 || original.0[2] == 0 || original.0[3] != 0 {
        return false;
    }

    let mut root = DivSlot([0; DIV_SLOT_BYTES]);
    let mut holder = DivSlot([0; DIV_SLOT_BYTES]);
    let mut ring = DivSlot([0; DIV_SLOT_BYTES]);

    let div_new: Two = unsafe { std::mem::transmute(config.div_new) };
    let div_style_mut: One = unsafe { std::mem::transmute(config.div_style_mut) };
    let div_push_any: Two = unsafe { std::mem::transmute(config.div_push_any) };
    let div_into_any: Two = unsafe { std::mem::transmute(config.div_into_any) };

    // SAFETY: all functions were uniquely located in the live Phoenix image, and each Div is a
    // fresh, aligned slot of the size checked by the structural GPUI locator.
    unsafe {
        div_new((&raw mut root) as usize, config.caller_loc);
        div_new((&raw mut holder) as usize, config.caller_loc);
        div_new((&raw mut ring) as usize, config.caller_loc);
    }

    let root_style = style::Style {
        flex: Some(style::Direction::Row),
        align: Some(style::Align::Center),
        justify: Some(style::Justify::Center),
        shrink: Some(0.0),
        padding: (pad > 0.0).then(|| style::Edges::all(pad)),
        ..style::Style::default()
    };
    let holder_style = style::Style {
        flex: Some(style::Direction::Row),
        align: Some(style::Align::Center),
        justify: Some(style::Justify::Center),
        inset: Some([Some(0.0); 4]),
        ..style::Style::default()
    };
    let ring_style = style::Style {
        width: Some(style::Length::Px(f32::from(side))),
        height: Some(style::Length::Px(f32::from(side))),
        min_width: Some(style::Length::Px(f32::from(side))),
        min_height: Some(style::Length::Px(f32::from(side))),
        shrink: Some(0.0),
        border: Some(style::Border {
            width: ring_width(side),
            color: style::Hsla::rgb(tone.rgb(), 1.0),
        }),
        radius: Some(f32::from(side) / 2.0),
        ..style::Style::default()
    };

    let root_at = unsafe { div_style_mut((&raw mut root) as usize) };
    let holder_at = unsafe { div_style_mut((&raw mut holder) as usize) };
    let ring_at = unsafe { div_style_mut((&raw mut ring) as usize) };
    if root_at == 0
        || holder_at == 0
        || ring_at == 0
        || !unsafe { style::write(root_at as *mut u8, &root_style) }
        || !unsafe { style::write(holder_at as *mut u8, &holder_style) }
        || !unsafe { style::write(ring_at as *mut u8, &ring_style) }
    {
        return false;
    }

    let mut ring_any = AnySlot([0; ANY_WORDS]);
    let mut holder_any = AnySlot([0; ANY_WORDS]);
    let mut root_any = AnySlot([0; ANY_WORDS]);

    // SAFETY: each element is moved exactly once into the next parent's child vector.
    unsafe {
        div_into_any((&raw mut ring_any) as usize, (&raw mut ring) as usize);
        div_push_any((&raw mut holder) as usize + config.children_at, (&raw mut ring_any) as usize);

        div_into_any((&raw mut holder_any) as usize, (&raw mut holder) as usize);
        div_push_any((&raw mut root) as usize + config.children_at, (&raw mut original) as usize);
        div_push_any((&raw mut root) as usize + config.children_at, (&raw mut holder_any) as usize);

        div_into_any((&raw mut root_any) as usize, (&raw mut root) as usize);
    }

    // The root owns the original avatar and the centred overlay. Replace the render result only
    // after every style and builder check above succeeded.
    // SAFETY: out is the valid result slot and root_any is a fully built AnyElement.
    unsafe {
        ptr::copy_nonoverlapping(root_any.0.as_ptr(), out as *mut usize, ANY_WORDS);
    }
    true
}

fn render_common(
    slot: usize,
    kind: CellKind,
    out: usize,
    state: usize,
    window: usize,
    cx: usize,
) -> usize {
    let original_ptr = ORIGINALS[slot].load(Ordering::Acquire);
    if original_ptr.is_null() {
        return out;
    }
    // SAFETY: the host stored the trampoline for the target this slot detours.
    let original: Render = unsafe { std::mem::transmute(original_ptr) };
    let Some(config) = CONFIG.get().copied() else {
        return unsafe { original(out, state, window, cx) };
    };
    let Some(avatar) = read_avatar(state, kind, config) else {
        return unsafe { original(out, state, window, cx) };
    };

    let status_at = avatar.avatar + config.status_at;
    let size_at = avatar.avatar + config.size_at;
    let inset_index = inset_size(avatar.side);
    if !write_byte(status_at, NO_STATUS) {
        return unsafe { original(out, state, window, cx) };
    }
    if let Some(index) = inset_index
        && !write_byte(size_at, index)
    {
        let _ = write_byte(status_at, avatar.status);
        return unsafe { original(out, state, window, cx) };
    }

    // SAFETY: the target has the renderer's four-argument ABI; only its own avatar cell is
    // temporarily changed for this synchronous render.
    let ret = match std::panic::catch_unwind(AssertUnwindSafe(|| unsafe {
        original(out, state, window, cx)
    })) {
        Ok(ret) => ret,
        Err(payload) => {
            let _ = write_byte(status_at, avatar.status);
            if inset_index.is_some() {
                let _ = write_byte(size_at, avatar.size_index);
            }
            std::panic::resume_unwind(payload);
        }
    };

    // Restore the avatar's live data immediately; the returned element has already captured the
    // smaller picture and no longer draws the client's status dot.
    let _ = write_byte(status_at, avatar.status);
    if inset_index.is_some() {
        let _ = write_byte(size_at, avatar.size_index);
    }
    if ret == 0 {
        return ret;
    }

    let pad = inset_padding(avatar.side, inset_index);
    let wrapped = std::panic::catch_unwind(AssertUnwindSafe(|| {
        add_ring(out, avatar.side, avatar.tone, pad, config)
    }))
    .unwrap_or(false);

    if wrapped {
        ret
    } else {
        // Re-render after restoring the status byte so a failed overlay does not leave an avatar
        // without its ordinary status dot.
        unsafe { original(out, state, window, cx) }
    }
}

unsafe extern "C-unwind" fn render_ref_0(out: usize, state: usize, window: usize, cx: usize) -> usize {
    render_common(0, CellKind::RefCell, out, state, window, cx)
}
unsafe extern "C-unwind" fn render_ref_1(out: usize, state: usize, window: usize, cx: usize) -> usize {
    render_common(1, CellKind::RefCell, out, state, window, cx)
}
unsafe extern "C-unwind" fn render_plain_0(out: usize, state: usize, window: usize, cx: usize) -> usize {
    render_common(2, CellKind::Plain, out, state, window, cx)
}
unsafe extern "C-unwind" fn render_plain_1(out: usize, state: usize, window: usize, cx: usize) -> usize {
    render_common(3, CellKind::Plain, out, state, window, cx)
}

unsafe extern "C-unwind" fn dot_metrics(
    out: *mut f32,
    size: u8,
    a: u8,
    b: u8,
) -> *mut f32 {
    let original_ptr = ORIGINAL_DOT.load(Ordering::Acquire);
    if original_ptr.is_null() {
        return out;
    }
    // SAFETY: this is the original status-dot metrics function found by the structural locator.
    let original: DotMetrics = unsafe { std::mem::transmute(original_ptr) };
    let result = unsafe { original(out, size, a, b) };
    if !out.is_null() {
        // The metrics are [x, y, width, height, radius]. Preserve position but remove the dot.
        // SAFETY: Phoenix's metrics function just wrote five f32s to this output slot.
        unsafe {
            out.add(2).write_unaligned(0.0);
            out.add(3).write_unaligned(0.0);
            out.add(4).write_unaligned(0.0);
        }
    }
    result
}

fn install_hook(
    api: Api,
    target: usize,
    detour: *mut c_void,
    original: *mut *mut c_void,
) -> Result<(), String> {
    if target == 0 {
        return Err("structural locator returned a null hook target".to_owned());
    }
    // SAFETY: target and detour were located/declared for the same native ABI.
    let status = unsafe {
        (api.hook)(
            api.context,
            ptr::with_exposed_provenance_mut(target),
            detour,
            original,
        )
    };
    if status != 0 {
        return Err(format!("Sunbird refused hook at {target:#x} (status {status})"));
    }
    HOOKED.lock().unwrap_or_else(PoisonError::into_inner).push(target);
    Ok(())
}

fn unhook_all() {
    let Some(api) = API.get().copied() else {
        return;
    };
    let targets = std::mem::take(&mut *HOOKED.lock().unwrap_or_else(PoisonError::into_inner));
    for target in targets.into_iter().rev() {
        // SAFETY: target is an address hooked by this plugin through this API.
        let _ = unsafe { (api.unhook)(api.context, ptr::with_exposed_provenance_mut(target)) };
    }
    for original in &ORIGINALS {
        original.store(ptr::null_mut(), Ordering::Release);
    }
    ORIGINAL_DOT.store(ptr::null_mut(), Ordering::Release);
}

fn convert_image<'a>(source: &'a PhoenixImage<'static>) -> PhoeCordImage<'a> {
    let build_id = source
        .build_id
        .as_ref()
        .and_then(|id| PhoeCordBuildId::from_bytes(id.as_bytes()));
    let segments = source
        .segments
        .iter()
        .map(|segment| PhoeCordSegment {
            addr: segment.addr,
            bytes: Cow::Borrowed(segment.bytes.as_ref()),
            executable: segment.executable,
            writable: segment.writable,
        })
        .collect();
    PhoeCordImage {
        path: source.path.clone(),
        format: PhoeCordFormat::Elf,
        build_id,
        segments,
        eh_frame_hdr: source.eh_frame_hdr,
        arm_exidx: source.arm_exidx,
        pdata: None,
        pointer_width: source.pointer_width,
        function_starts: None,
        data_hits: DataHits::default(),
    }
}

fn locate_and_hook(api: Api) -> Result<(), String> {
    // Sunbird keeps its code index for the process lifetime. Its Parts layout is versioned and
    // intentionally shared between separately compiled native libraries.
    let parts_ptr = unsafe { (api.index)(api.context) };
    if parts_ptr.is_null() {
        return Err("Sunbird has no Phoenix code index".to_owned());
    }
    let parts: &'static Parts = unsafe { &*parts_ptr.cast::<Parts>() };
    if parts.version != PARTS_VERSION {
        return Err(format!("Sunbird code index version {} is not supported", parts.version));
    }

    // Find the loaded ELF image whose lowest segment is the base of Sunbird's index.
    let images = unsafe { PhoenixImage::loaded() };
    let source = images
        .iter()
        .find(|image| image.segments.iter().map(|segment| segment.addr).min() == Some(parts.base))
        .ok_or("could not match Sunbird's index to the loaded Discord ELF image")?;
    let image = convert_image(source);
    // SAFETY: parts is Sunbird's process-lifetime shared index for this exact image. The
    // structural locator crate's Parts v1 layout matches the host and checks its version.
    let index = unsafe { Index::from_parts(&image, Isa::HOST, parts) }?;

    let avatar = avatar_layout(&index)?;
    if avatar.at != 8 || avatar.status_at.is_none() || avatar.size_at >= avatar.len {
        return Err(format!("avatar status layout is incomplete for this Discord build: {avatar:?}"));
    }

    let gpui = gpui(&index)?;
    let layout = gpui_layouts(&index, &gpui)?;
    if let Some(reason) = style::moved(&layout.style) {
        return Err(format!("GPUI StyleRefinement layout is not supported: {reason}"));
    }
    if layout.div.size > DIV_SLOT_BYTES || layout.div.children + 8 * ANY_WORDS > layout.div.size {
        return Err("GPUI Div layout exceeds the native overlay's checked buffer".to_owned());
    }
    let div_push_any = gpui.div_push_any.ok_or("Phoenix no longer exposes Div::push_any")?;

    let config = Config {
        avatar_at: avatar.at,
        avatar_len: avatar.len,
        size_at: avatar.size_at,
        status_at: avatar.status_at.ok_or("avatar status byte missing")?,
        children_at: layout.div.children,
        caller_loc: gpui.caller_loc,
        div_new: gpui.div_new,
        div_style_mut: gpui.div_style_mut,
        div_push_any,
        div_into_any: gpui.div_into_any,
    };
    CONFIG.set(config).map_err(|_| "RadialStatus was already initialized".to_owned())?;

    let targets = [
        (avatar.render_closure, 0usize, render_ref_0 as *const () as *mut c_void),
        (avatar.twin.unwrap_or(0), 1usize, render_ref_1 as *const () as *mut c_void),
        (avatar.plain[0], 2usize, render_plain_0 as *const () as *mut c_void),
        (avatar.plain[1], 3usize, render_plain_1 as *const () as *mut c_void),
    ];
    let mut seen = std::collections::HashSet::new();
    let mut count = 0usize;
    for (target, slot, detour) in targets {
        if target == 0 || !seen.insert(target) {
            continue;
        }
        install_hook(api, target, detour, ORIGINALS[slot].as_ptr())?;
        count += 1;
    }
    if count == 0 {
        return Err("the avatar renderer locator found no hookable closures".to_owned());
    }

    match status_dot_metrics(&index) {
        Ok(metrics) => {
            if let Err(error) = install_hook(
                api,
                metrics,
                dot_metrics as *const () as *mut c_void,
                ORIGINAL_DOT.as_ptr(),
            ) {
                log(1, &format!("RadialStatus: rings enabled, but neighbouring dots remain: {error}"));
            }
        }
        Err(error) => {
            log(1, &format!("RadialStatus: rings enabled, but neighbouring dot metrics were not found: {error}"));
        }
    }

    log(2, &format!(
        "RadialStatus enabled for {} avatar render path(s); status byte +{:#x}, size byte +{:#x}",
        count, config.status_at, config.size_at
    ));
    Ok(())
}

/// Sunbird calls this once when the plugin's native library is loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sunbird_native_init(api: *const Api) -> i32 {
    if api.is_null() {
        return -1;
    }
    // SAFETY: Sunbird passes its versioned API table, valid for the process lifetime.
    let api = unsafe { *api };
    if api.version != API_VERSION {
        return -2;
    }
    let _ = API.set(api);
    match std::panic::catch_unwind(AssertUnwindSafe(|| locate_and_hook(api))) {
        Ok(Ok(())) => 0,
        Ok(Err(error)) => {
            unhook_all();
            log(1, &format!("RadialStatus disabled safely: {error}"));
            -3
        }
        Err(_) => {
            unhook_all();
            log(1, "RadialStatus disabled safely after an internal panic");
            -4
        }
    }
}

/// Sunbird calls this before unloading the native library.
#[unsafe(no_mangle)]
pub extern "C" fn sunbird_native_unload() {
    unhook_all();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_bytes_map_to_the_expected_ring_colours() {
        assert_eq!(Tone::from_status(0).map(Tone::rgb), Some(0x23a55a));
        assert_eq!(Tone::from_status(1).map(Tone::rgb), Some(0xf0b232));
        assert_eq!(Tone::from_status(2).map(Tone::rgb), Some(0xf23f43));
        assert_eq!(Tone::from_status(3).map(Tone::rgb), Some(0x80848e));
        assert_eq!(Tone::from_status(4).map(Tone::rgb), Some(0x593695));
        assert_eq!(Tone::from_status(0xff), None);
        assert_eq!(Tone::from_status(5), None);
    }

    #[test]
    fn ring_insets_preserve_the_original_avatar_footprint() {
        assert_eq!(inset_size(40).map(|i| SIDES[usize::from(i)]), Some(32));
        assert_eq!(inset_padding(40, inset_size(40)), 4.0);
        assert_eq!(inset_size(72).map(|i| SIDES[usize::from(i)]), Some(60));
        assert_eq!(inset_padding(72, inset_size(72)), 6.0);
        assert_eq!(inset_size(16), None);
        assert_eq!(inset_size(96), None);
        assert_eq!(inset_size(120), None);
        assert_eq!(inset_size(152), None);
    }

    #[test]
    fn small_and_large_avatars_use_the_reference_ring_widths() {
        assert_eq!(ring_width(24), 1.5);
        assert_eq!(ring_width(40), 2.0);
        assert_eq!(ring_gap(72), 2.0);
        assert_eq!(ring_gap(80), 3.0);
    }
}
