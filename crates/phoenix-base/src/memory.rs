use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

const SETTLE: Duration = Duration::from_secs(2);
const PERIOD: Duration = Duration::from_secs(30);

/// Idle trim interval. `PHX_TRIM_SECS` overrides it for measuring how much of
/// the heap glibc can actually return; 0 disables the periodic trim.
fn period() -> Option<Duration> {
    static OVERRIDE: OnceLock<Option<Duration>> = OnceLock::new();
    *OVERRIDE.get_or_init(|| {
        let secs = std::env::var("PHX_TRIM_SECS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(PERIOD.as_secs());
        (secs > 0).then(|| Duration::from_secs(secs))
    })
}

struct Trimmer {
    due: Mutex<Option<Instant>>,
    wake: Condvar,
}

fn trimmer() -> &'static Trimmer {
    static T: OnceLock<Trimmer> = OnceLock::new();
    T.get_or_init(|| {
        std::thread::Builder::new()
            .name("phoenix-trim".into())
            .stack_size(64 * 1024)
            .spawn(run)
            .ok();
        Trimmer { due: Mutex::new(None), wake: Condvar::new() }
    })
}

pub fn init() {
    trimmer();
}

/// Allocator tuning, called first thing in `main` before any thread starts.
///
/// With the `mimalloc` feature this applies [`crate::alloc::PhoenixAlloc`]'s
/// memory-first settings (immediate purge, commit pages on first touch). The
/// default build uses the system allocator, and glibc is kept at one arena as
/// measured in `docs/perf.md`.
pub fn tune_allocator() {
    #[cfg(all(feature = "mimalloc", not(feature = "memprof")))]
    crate::alloc::init();
    // `memprof` wraps the system allocator, so tune glibc even if the (unused)
    // mimalloc feature is also on.
    #[cfg(all(any(feature = "memprof", not(feature = "mimalloc")), target_os = "linux", target_env = "gnu"))]
    {
        // One arena keeps all allocations in a single heap instead of leaving a
        // second arena's worth of live pages behind (65 MB in the last release
        // split). `PHX_ARENA_MAX=2` restores the old per-thread behaviour if the
        // extra lock contention ever shows up in frame times.
        let arenas = std::env::var("PHX_ARENA_MAX")
            .ok()
            .and_then(|v| v.parse::<libc::c_int>().ok())
            .filter(|n| *n >= 1)
            .unwrap_or(1);
        // SAFETY: `mallopt` only changes allocator tuning, before other threads start.
        unsafe {
            libc::mallopt(libc::M_ARENA_MAX, arenas);
        }
    }
}

pub fn release_soon() {
    let t = trimmer();
    let Ok(mut due) = t.due.lock() else { return };
    *due = Some(Instant::now() + SETTLE);
    t.wake.notify_one();
}

fn run() {
    let t = trimmer();
    let mut last = Instant::now();
    loop {
        let Ok(mut due) = t.due.lock() else { return };
        loop {
            let now = Instant::now();
            let deadline = match *due {
                Some(d) => d,
                None => match period() {
                    Some(p) => last + p,
                    None => {
                        due = match t.wake.wait(due) {
                            Ok(g) => g,
                            Err(_) => return,
                        };
                        continue;
                    }
                },
            };
            if now >= deadline {
                break;
            }
            due = match t.wake.wait_timeout(due, deadline - now) {
                Ok((g, _)) => g,
                Err(_) => return,
            };
        }
        *due = None;
        drop(due);
        let t0 = Instant::now();
        trim();
        crate::perf::span("malloc_trim", t0);
        #[cfg(feature = "memprof")]
        crate::memprof::dump();
        last = Instant::now();
    }
}

#[cfg(all(feature = "mimalloc", not(feature = "memprof")))]
fn trim() {
    // With `mi_option_purge_delay = 0` most pages are already gone on free;
    // this also collects abandoned segments from exited threads.
    crate::alloc::trim();
}

#[cfg(all(any(feature = "memprof", not(feature = "mimalloc")), target_os = "linux", target_env = "gnu"))]
fn trim() {
    // SAFETY: malloc_trim only returns free heap pages to the kernel.
    unsafe {
        libc::malloc_trim(0);
    }
}

#[cfg(target_os = "linux")]
pub fn map_file(path: &std::path::Path) -> Option<&'static [u8]> {
    use std::os::fd::AsRawFd;
    let file = std::fs::File::open(path).ok()?;
    let len = usize::try_from(file.metadata().ok()?.len()).ok().filter(|l| *l > 0)?;
    // SAFETY: read-only private mapping that is never unmapped, so the slice lives for the whole process.
    unsafe {
        let ptr = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0);
        if ptr == libc::MAP_FAILED {
            return None;
        }
        Some(std::slice::from_raw_parts(ptr.cast::<u8>(), len))
    }
}

#[cfg(not(target_os = "linux"))]
pub fn map_file(_: &std::path::Path) -> Option<&'static [u8]> {
    None
}

#[cfg(all(any(feature = "memprof", not(feature = "mimalloc")), not(all(target_os = "linux", target_env = "gnu"))))]
fn trim() {}
