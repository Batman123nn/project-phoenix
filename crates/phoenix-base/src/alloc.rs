//! Phoenix's global allocator.
//!
//! This is our own allocator entry point, but it deliberately does not
//! reimplement a general-purpose malloc: getting every size, alignment,
//! thread and realloc case right is a project of its own, and a bug there is
//! silent memory corruption. The backend is mimalloc 3, the hardened
//! allocator RustCord also ships, wrapped here so Phoenix owns the tuning.
//!
//! The defaults are chosen for resident memory rather than throughput:
//!
//! - freed pages are purged immediately instead of being kept for a delayed
//!   reuse (`mi_option_purge_delay = 0`),
//! - page memory is committed on first touch instead of eagerly
//!   (`mi_option_page_commit_on_demand = 1`),
//! - the idle trimmer calls [`trim`] (`mi_collect`), which returns abandoned
//!   segments as well.
//!
//! `PHX_MI_PURGE_DELAY`, `PHX_MI_COMMIT_ON_DEMAND`,
//! `PHX_MI_RECLAIM_ON_FREE` and `PHX_MI_VISIT_ABANDONED` override option
//! values for an A/B run without a rebuild. `PHX_MI_AGGRESSIVE=1` makes idle
//! trim force a full collect.

use std::alloc::{GlobalAlloc, Layout};
use std::ffi::c_void;

use libmimalloc_sys as mi;

/// `mi_option_purge_delay` (mimalloc 3): purge delay in milliseconds; 0 means
/// immediately, -1 disables purging.
const OPTION_PURGE_DELAY: i32 = 15;
/// `mi_option_page_commit_on_demand` (mimalloc 3).
const OPTION_PAGE_COMMIT_ON_DEMAND: i32 = 40;
/// `mi_option_page_reclaim_on_free` (mimalloc 3): let a free reclaim an
/// abandoned page even when another thread owns it.
const OPTION_PAGE_RECLAIM_ON_FREE: i32 = 35;
/// `mi_option_visit_abandoned` (mimalloc 3): let a collect visit the heaps of
/// exited threads, which is what returns their segments.
const OPTION_VISIT_ABANDONED: i32 = 28;

/// The allocator installed by the `discord-phoenix` binary.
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
        // SAFETY: `ptr` came from this allocator and `new_size` is the new
        // requested size.
        unsafe { mi::mi_realloc_aligned(ptr as *mut c_void, new_size, layout.align()) as *mut u8 }
    }
}

fn option(name: &str, default: i32) -> i32 {
    std::env::var(name).ok().and_then(|v| v.parse::<i64>().ok()).and_then(|v| i32::try_from(v).ok()).unwrap_or(default)
}

/// Applies the memory-first mimalloc settings.
///
/// Must be called before other threads start allocating (first thing in
/// `main`); changing the options later is allowed by mimalloc but only affects
/// new pages.
pub fn init() {
    let purge = option("PHX_MI_PURGE_DELAY", 0);
    let commit = option("PHX_MI_COMMIT_ON_DEMAND", 1);
    let reclaim = option("PHX_MI_RECLAIM_ON_FREE", 1);
    let visit = option("PHX_MI_VISIT_ABANDONED", 1);
    // SAFETY: the option API only changes allocator tuning and `init` runs
    // before the worker threads start.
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

/// Returns unused mimalloc segments to the operating system.
pub fn trim() {
    // SAFETY: `mi_collect` only frees allocator-owned, unused memory.
    // `force` also visits abandoned segments and purges more eagerly; it costs
    // a little more, so it is opt-in for the smallest-RSS setting.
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
        // of its current size.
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
