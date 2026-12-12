use std::alloc::{GlobalAlloc, Layout};
use std::ffi::c_void;

use libmimalloc_sys as mi;

const OPTION_PURGE_DELAY: i32 = 15;
const OPTION_PAGE_COMMIT_ON_DEMAND: i32 = 40;
const OPTION_PAGE_RECLAIM_ON_FREE: i32 = 35;
const OPTION_VISIT_ABANDONED: i32 = 28;

pub struct PhoenixAlloc;

unsafe impl GlobalAlloc for PhoenixAlloc {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: `layout` is a valid allocation request.
        unsafe { mi::mi_malloc_aligned(layout.size(), layout.align()) as *mut u8 }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: `layout` is a valid allocation request.
        unsafe { mi::mi_zalloc_aligned(layout.size(), layout.align()) as *mut u8 }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        // SAFETY: `ptr` came from this allocator.
        unsafe { mi::mi_free(ptr as *mut c_void) }
    }

    #[inline]
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: `ptr` came from this allocator and `new_size` is the new size.
        unsafe { mi::mi_realloc_aligned(ptr as *mut c_void, new_size, layout.align()) as *mut u8 }
    }
}

fn option(name: &str, default: i32) -> i32 {
    std::env::var(name).ok().and_then(|v| v.parse::<i64>().ok()).and_then(|v| i32::try_from(v).ok()).unwrap_or(default)
}

pub fn init() {
    let purge = option("PHX_MI_PURGE_DELAY", 0);
    let commit = option("PHX_MI_COMMIT_ON_DEMAND", 1);
    let reclaim = option("PHX_MI_RECLAIM_ON_FREE", 1);
    let visit = option("PHX_MI_VISIT_ABANDONED", 1);
    // SAFETY: the option API only changes allocator tuning and `init` runs
    unsafe {
        mi::mi_option_set(OPTION_PURGE_DELAY, purge.into());
        mi::mi_option_set(OPTION_PAGE_COMMIT_ON_DEMAND, commit.into());
        mi::mi_option_set(OPTION_PAGE_RECLAIM_ON_FREE, reclaim.into());
        mi::mi_option_set(OPTION_VISIT_ABANDONED, visit.into());
    }
}

fn aggressive() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("PHX_MI_AGGRESSIVE").is_ok_and(|v| v != "0" && !v.is_empty()))
}

pub fn trim() {
    // SAFETY: `mi_collect` only frees allocator-owned, unused memory.
    unsafe { mi::mi_collect(aggressive()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_allocations() {
        let a = PhoenixAlloc;
        let small = Layout::from_size_align(96, 16).unwrap();
        let big = Layout::from_size_align(256, 16).unwrap();
        let zeroed = Layout::from_size_align(64, 8).unwrap();
        // SAFETY: every pointer is allocated by `a` and freed with the layout
        unsafe {
            let p = a.alloc(small);
            assert!(!p.is_null(), "allocation failed");
            std::ptr::write_bytes(p, 0xab, small.size());
            let p = a.realloc(p, small, big.size());
            assert!(!p.is_null(), "reallocation failed");
            assert_eq!(*p, 0xab);
            let z = a.alloc_zeroed(zeroed);
            assert!(!z.is_null(), "zeroed allocation failed");
            assert!(std::slice::from_raw_parts(z, zeroed.size()).iter().all(|b| *b == 0));
            a.dealloc(p, big);
            a.dealloc(z, zeroed);
        }
    }

    #[test]
    fn trim_is_safe_with_nothing_allocated() {
        trim();
    }
}
