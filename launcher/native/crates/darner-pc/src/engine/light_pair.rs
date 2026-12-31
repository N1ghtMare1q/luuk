//! Opt-in two-part lighting for the retail 1.0.2.1 phase ABI.
//! Reference for the game-specific boundaries and bindings: skuzadev, lixonik
//! and contributors, VODKA apps/larp/src/subrender.rs, revision 6fe66cacca.
//! https://git.org.jm/admin/vodka/src/commit/6fe66caccaaf9b9ebd8b72024b08fc2ab2a7738a/apps/larp/src/subrender.rs
//! Phase selection, scheduling and timings here use Darner's own recorder.
use std::{
    cell::Cell,
    sync::{
        Condvar, Mutex, OnceLock,
        atomic::{AtomicU8, AtomicUsize, Ordering::*},
    },
    time::Instant,
};

const IMAGE: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";
static BASE: AtomicUsize = AtomicUsize::new(0);
static TLS: AtomicUsize = AtomicUsize::new(0);
static FREE: AtomicUsize = AtomicUsize::new(0);
static SOURCE: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static SIGNAL: Mutex<u8> = Mutex::new(0);
/// Lock-free copy of `SIGNAL`, written only under its lock, read first so that
/// repeated signals and already satisfied waits never touch the mutex.
static STAGE: AtomicU8 = AtomicU8::new(0);
static WAKE: Condvar = Condvar::new();
thread_local! {static ROLE:Cell<u8>=const{Cell::new(0)};}
#[repr(C, align(16))]
struct Extra([AtomicUsize; 4]);
static SECOND: Extra = Extra([const { AtomicUsize::new(0) }; 4]);
fn extra() -> usize {
    std::ptr::addr_of!(SECOND) as usize
}
fn addr(r: usize) -> usize {
    BASE.load(Acquire) + r
}
fn tick() -> usize {
    static TIME: OnceLock<Instant> = OnceLock::new();
    TIME.get_or_init(Instant::now).elapsed().as_micros() as usize
}
static START: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static END: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
static BLOCK: AtomicUsize = AtomicUsize::new(0);
static ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub(crate) fn trial(name: &str) {
    if BASE.load(Acquire) == 0 || std::env::var("DARNER_PAIR_AB").as_deref() != Ok("1") {
        return;
    }
    match name {
        "warm_single" => ENABLED.store(false, Release),
        "warm_pair" => ENABLED.store(true, Release),
        _ => return,
    }
    tracing::info!("lighting trial: {name}");
}
static CUT: AtomicUsize = AtomicUsize::new(0);
static SUM: [AtomicUsize; 6] = [const { AtomicUsize::new(0) }; 6];
fn report() {
    let [a, b] = START.each_ref().map(|x| x.load(Acquire));
    let [c, d] = END.each_ref().map(|x| x.load(Acquire));
    let wait = BLOCK.load(Relaxed);
    let overlap = c.min(d).saturating_sub(a.max(b));
    let busy = overlap.saturating_sub(wait);
    let n = SUM[0].fetch_add(1, Relaxed) + 1;
    for (s, t) in SUM[1..].iter().zip([
        c.saturating_sub(a),
        d.saturating_sub(b),
        wait,
        busy,
        c.max(d).saturating_sub(a.min(b)),
    ]) {
        s.fetch_add(t, Relaxed);
    }
    if n.is_multiple_of(120) {
        let vals = SUM
            .each_ref()
            .map(|s| s.swap(0, Relaxed) as f64 / n as f64 / 1000.);
        tracing::info!(
            "two-part lighting: {n} pairs, A={:.2} B={:.2} blocked={:.2} overlap_min={:.2} span={:.2} ms",
            vals[1],
            vals[2],
            vals[3],
            vals[4],
            vals[5]
        );
    }
}
fn signal(stage: u8) {
    // Fast path: part A reports progress at every marker; only the first
    // report of each stage has to take the lock and wake part B.
    if STAGE.load(Acquire) >= stage {
        return;
    }
    let mut done = SIGNAL.lock().unwrap_or_else(|e| e.into_inner());
    if stage > *done {
        *done = stage;
        STAGE.store(stage, Release);
        WAKE.notify_all();
    }
}
fn require(stage: u8) {
    if ROLE.get() != 2 {
        return;
    }
    // Fast path: A is usually ahead of B, so most waits are already met.
    if STAGE.load(Acquire) >= stage {
        return;
    }
    let t = tick();
    let guard = SIGNAL.lock().unwrap_or_else(|e| e.into_inner());
    if *guard < stage {
        drop(
            WAKE.wait_while(guard, |s| *s < stage)
                .unwrap_or_else(|e| e.into_inner()),
        );
        BLOCK.fetch_add(tick() - t, Relaxed);
    }
}
pub(super) fn run(phase: usize, work: impl FnOnce() -> u64) -> u64 {
    if LIVE.load(Acquire) == 0 || phase == 0 {
        return work();
    }
    let part = if phase == extra() {
        2
    } else if SOURCE.compare_exchange(phase, 0, AcqRel, Acquire).is_ok() {
        1
    } else {
        return work();
    };
    let i = part as usize - 1;
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    if SEEN.fetch_or(part as usize, Relaxed) & part as usize == 0 {
        tracing::info!("lighting part {part} started");
    }
    let old = ROLE.replace(part);
    START[i].store(tick(), Release);
    let result = work();
    if part == 1 {
        if CUT.load(Relaxed) == 0 {
            ENABLED.store(false, Release);
            tracing::warn!("lighting: missing boundary, disabling future pairs");
        }
        signal(2);
    }
    END[i].store(tick(), Release);
    ROLE.set(old);
    if LIVE.fetch_and(!(part as usize), AcqRel) == part as usize {
        report();
    }
    result
}
fn room(read: usize, write: usize, count: usize) -> bool {
    read < 128 && write < 128 && (4..=120).contains(&count) && (read + count) % 128 == write
}
// The render thread still owns the phase list. The task queue is built later.
pub(super) unsafe fn queue(list: usize) {
    if BASE.load(Acquire) == 0 || !ENABLED.load(Acquire) || list == 0 || LIVE.load(Acquire) != 0 {
        return;
    }
    unsafe {
        let w = (list + 0x450) as *mut u32;
        let read = w.add(1).read() as usize;
        let n = w.add(2).read() as usize;
        let write = w.read() as usize;
        if !room(read, write, n) {
            return;
        }
        let flags = *((list + 0x530) as *const usize);
        if flags == 0 || *((flags + 4) as *const u32) == 0x80000000 {
            return;
        }
        let at = |i: usize| ((list + 0x50) as *mut usize).add((read + 1 + i) % 128);
        for i in 0..n {
            let p = at(i).read();
            if p == 0
                || p == extra()
                || *((p + 0x1c) as *const u32) != 1
                || *((p + 8) as *const usize) != addr(0x15b4aa0)
                || *(p as *const usize) != 0
            {
                continue;
            }
            if LIVE.compare_exchange(0, 3, AcqRel, Acquire).is_err() {
                return;
            }
            {
                let mut stage = SIGNAL.lock().unwrap_or_else(|e| e.into_inner());
                *stage = 0;
                STAGE.store(0, Release);
            }
            BLOCK.store(0, Relaxed);
            CUT.store(0, Relaxed);
            let payload = [
                0,
                addr(0x15b4ab0),
                *((p + 16) as *const usize),
                *((p + 24) as *const usize),
            ];
            for (target, value) in SECOND.0.iter().zip(payload) {
                target.store(value, Relaxed);
            }
            SOURCE.store(p, Release);
            for k in (i + 1..n).rev() {
                at(k + 1).write(at(k).read());
            }
            at(i + 1).write(extra());
            w.write(((write + 1) % 128) as u32);
            w.add(2).write(n as u32 + 1);
            return;
        }
    }
}
// Called only for a live task under the engine's take lock.
pub(super) unsafe fn rank(task: usize) -> u8 {
    if LIVE.load(Acquire) == 0 {
        return 0;
    }
    let phase = unsafe { *(task as *const usize) };
    if phase == extra() {
        2
    } else if phase != 0 && phase == SOURCE.load(Acquire) {
        1
    } else {
        0
    }
}
unsafe fn local() -> usize {
    let vector: *const usize;
    unsafe {
        core::arch::asm!("mov {}, gs:[0x58]",out(reg) vector,options(nostack,readonly,preserves_flags));
        vector.add(TLS.load(Relaxed)).read()
    }
}
extern "system" fn recycle(owner: usize, p: usize) -> u64 {
    unsafe {
        if p == extra() {
            *((local() + 0x10e8) as *mut usize) = 0;
            return 0;
        }
        let f: extern "system" fn(usize, usize) -> u64 = std::mem::transmute(FREE.load(Acquire));
        f(owner, p)
    }
}
unsafe fn bind(ctx: usize, descriptor: usize) {
    unsafe {
        let id = *(addr(descriptor + 64) as *const u16) as usize;
        let slot = id / 4;
        if id == 0 || slot >= 880 {
            return;
        }
        let place = (ctx + 0x5540 + 8 * slot) as *mut usize;
        if place.read() == addr(descriptor) {
            return;
        }
        place.write(addr(descriptor));
        *((ctx + 32) as *mut u64) |= 1u64 << (12 + id % 4);
        let notify: extern "system" fn(usize, u32, u32) = std::mem::transmute(addr(0x4da8e20));
        notify(ctx, id as u32, 0);
        *((ctx + 0x70c0 + slot * 2) as *mut u16) = 0;
    }
}
// The second context needs the per-thread bindings that precede the split.
unsafe fn prepare_second() {
    unsafe {
        let t = local();
        let ctx = *((t + 0x12a8) as *const usize);
        *((t + 0x973) as *mut u8) = 1;
        *((t + 0x974) as *mut u32) = 0;
        *((t + 0x9a0) as *mut u32) = 0;
        *((t + 0x9a4) as *mut u16) = 1;
        if ctx != 0 {
            let bind_g: extern "system" fn(usize) = std::mem::transmute(addr(0x50d0d10));
            bind_g(ctx);
            bind(ctx, 0x876a750);
            bind(ctx, 0x876f2a0);
        }
        for r in [0x50ccb70, 0x1d9c50, 0x1d9cf0, 0x3574440] {
            let call: extern "system" fn() = std::mem::transmute(addr(r));
            call();
        }
    }
}
extern "system" fn boundary(ctx: usize, id: u32) -> usize {
    match (ROLE.get(), id) {
        (2, 0x3f) => {
            unsafe { prepare_second() };
            0
        }
        (1, 0x49) => {
            CUT.store(1, Relaxed);
            signal(2);
            addr(0x15b6d84)
        }
        _ => {
            let _ = marker(ctx, id);
            addr(if id == 0x3f { 0x15b4b76 } else { 0x15b5c6b })
        }
    }
}
fn marker(ctx: usize, id: u32) -> u64 {
    let f: extern "system" fn(usize, u32) -> u64 = unsafe { std::mem::transmute(addr(0x369a50)) };
    f(ctx, id)
}
extern "system" fn progress(ctx: usize, id: u32) -> u64 {
    if ROLE.get() == 1 {
        signal(1);
    }
    marker(ctx, id)
}
extern "system" fn history(a: usize, b: usize, c: usize, d: usize) -> u64 {
    require(1);
    let f: extern "system" fn(usize, usize, usize, usize) -> u64 =
        unsafe { std::mem::transmute(addr(0x3298510)) };
    f(a, b, c, d)
}
extern "system" fn finish(ctx: usize, id: u32) -> u64 {
    require(2);
    marker(ctx, id)
}
// The two original call sites have aligned stack and a shadow area. Branch
// into a normal call and resume at the selected instruction, balancing CET.
static TAIL: AtomicUsize = AtomicUsize::new(0);
#[unsafe(naked)]
unsafe extern "system" fn branch() {
    core::arch::naked_asm!(
 "call {choose}",
 "test rax,rax",
 "jnz 2f",
 "mov rdi,rbx",
 "jmp qword ptr [rip + {tail}]",
 "2: jmp rax",
 choose=sym boundary,tail=sym TAIL)
}
fn expected(site: usize, destination: usize) -> [u8; 5] {
    let mut ins = [0xe8; 5];
    ins[1..].copy_from_slice(&((destination as i64 - site as i64 - 5) as i32).to_le_bytes());
    ins
}
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    if std::env::var("DARNER_PAIR").as_deref() != Ok("1") {
        return Ok(());
    }
    // Everything up to the first patch only reads: a mismatch turns the pair
    // off and the title starts as usual instead of refusing to start.
    match unsafe { verify(base) } {
        Ok(index) => install_verified(base, index),
        Err(why) => {
            tracing::warn!("{why}; two-part lighting stays off");
            Ok(())
        }
    }
}
const FREE_BYTES: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x20];
const SITES: [(usize, u8); 5] = [(0x15b4b71, 0x3f), (0x15b58ae, 0x47), (0x15b5c66, 0x49), (0x15b6207, 0), (0x15b644a, 0x4e)];
fn site_target(id: u8) -> usize {
    match id {
        0x3f | 0x49 => branch as *const () as usize,
        0x47 => progress as *const () as usize,
        0 => history as *const () as usize,
        _ => finish as *const () as usize,
    }
}
/// Reads only. The TLS index when every byte the pair patches is as expected.
unsafe fn verify(base: usize) -> Result<u32, String> {
    if crate::title::BUILD != IMAGE {
        return Err("lighting pair: incompatible game version".into());
    }
    let index = darner_loader::title_tls_index().ok_or("lighting pair: TLS unavailable")?;
    if index != 0 {
        return Err("lighting pair: requires native static TLS".into());
    }
    let check = |at: usize, b: &[u8]| -> Result<(), String> {
        if unsafe { std::slice::from_raw_parts((base + at) as *const u8, b.len()) } != b {
            return Err(format!("lighting pair: unexpected code at {at:x}"));
        }
        Ok(())
    };
    check(0x4ea5b20, &FREE_BYTES)?;
    check(0x4ea5b43, &[0x48, 0xc7, 0x80, 0xe8, 0x10, 0, 0, 0, 0, 0, 0])?;
    check(0x15b4aa0, &[0xe9, 11, 0, 0, 0])?;
    check(0x15b4ab0, &[65, 87, 65, 86, 65, 85, 65, 84])?;
    check(
        0x15b5c3c,
        &[
            0x8b, 5, 0xea, 0x2e, 0x85, 5, 0x65, 0x48, 0x8b, 0x0c, 0x25, 0x58, 0, 0, 0,
        ],
    )?;
    check(
        0x15b6d84,
        &[0xe8, 0xf7, 0x65, 0xa7, 0, 0xe8, 0xd2, 0xd3, 0xa4, 3],
    )?;
    for (site, id) in SITES {
        if id != 0 {
            check(site - 5, &[0xba, id, 0, 0, 0])?;
        }
        check(
            site,
            &expected(site, if id == 0 { 0x3298510 } else { 0x369a50 }),
        )?;
    }
    Ok(index)
}
/// Patches; a failure here is after the first change and stops the start.
fn install_verified(base: usize, index: u32) -> Result<(), String> {
    let free = FREE_BYTES;
    let sites = SITES.map(|(site, id)| (site, id, site_target(id)));
    TLS.store(index as usize, Relaxed);
    TAIL.store(base + 0x15b5c3c, Release);
    // Installation is during startup. Any failure stops launch before the title runs.
    unsafe {
        darner_loader::detour(
            base + 0x4ea5b20,
            &free,
            &[],
            recycle as *const () as usize,
            &FREE,
        )
        .map_err(|e| e.to_string())?;
        for (site, id, target) in sites {
            let old = expected(site, if id == 0 { 0x3298510 } else { 0x369a50 });
            if id == 0x3f || id == 0x49 {
                darner_loader::branch_from_call(base + site, &old, target)
            } else {
                darner_loader::call_site(base + site, &old, target)
            }
            .map_err(|e| e.to_string())?;
        }
    }
    BASE.store(base, Release);
    tracing::info!("two-part lighting: verified and installed");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_phase_ring() {
        for i in 0..128 {
            for n in 4..=120 {
                assert!(room(i, (i + n) % 128, n));
                assert!(!room(i, (i + n + 1) % 128, n));
            }
        }
        assert!(!room(0, 121, 121));
        assert!(!room(128, 4, 4));
    }
    #[test]
    fn lighting_calls() {
        assert_eq!(expected(0x15b4b71, 0x369a50), [232, 218, 78, 219, 254]);
        assert_eq!(expected(0x15b6207, 0x3298510), [232, 4, 35, 206, 1]);
    }
}
