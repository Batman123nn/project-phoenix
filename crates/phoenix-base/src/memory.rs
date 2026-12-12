use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

const SETTLE: Duration = Duration::from_secs(2);
const PERIOD: Duration = Duration::from_secs(30);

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

pub fn tune_allocator() {
    #[cfg(all(feature = "mimalloc", not(feature = "memprof")))]
    crate::alloc::init();
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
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
        trim_font_pages();
        crate::perf::span("malloc_trim", t0);
        #[cfg(feature = "memprof")]
        crate::memprof::dump();
        last = Instant::now();
    }
}

#[cfg(all(feature = "mimalloc", not(feature = "memprof")))]
fn trim() {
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

#[cfg(target_os = "linux")]
pub fn trim_font_pages() {
    use std::sync::OnceLock;
    const EXT: [&str; 8] = ["ttf", "ttc", "otf", "otc", "pfb", "pcf", "woff", "woff2"];
    static OFF: OnceLock<bool> = OnceLock::new();
    if *OFF.get_or_init(|| std::env::var_os("PHX_KEEP_FONT_PAGES").is_some()) {
        return;
    }
    let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else { return };
    for line in maps.lines() {
        let mut fields = line.split_whitespace();
        let Some(range) = fields.next() else { continue };
        let Some(perms) = fields.next() else { continue };
        if !perms.starts_with('r') || fields.nth(2).is_none() {
            continue;
        }
        let Some((start, end)) = range.split_once('-') else { continue };
        let Some(rest) = fields.next() else { continue };
        let mut path = rest.to_string();
        for more in fields {
            path.push(' ');
            path.push_str(more);
        }
        if !path.contains('/') {
            continue;
        }
        let Some(ext) = path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()) else { continue };
        if !EXT.contains(&ext.as_str()) {
            continue;
        }
        let (Ok(start), Ok(end)) = (usize::from_str_radix(start, 16), usize::from_str_radix(end, 16)) else { continue };
        // SAFETY: the range comes from this process's own mapping table; dropping the resident pages of a read-only
        // private file mapping only makes the next access read them from the file again.
        unsafe {
            libc::madvise(start as *mut libc::c_void, end.saturating_sub(start), libc::MADV_DONTNEED);
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn trim_font_pages() {}

#[cfg(all(any(feature = "memprof", not(feature = "mimalloc")), not(all(target_os = "linux", target_env = "gnu"))))]
fn trim() {}
