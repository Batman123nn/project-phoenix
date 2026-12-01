use std::sync::atomic::{AtomicU32, Ordering};

static VIEWPORT_W_CSS: AtomicU32 = AtomicU32::new(0);

pub fn viewport_w_css() -> f32 {
    f32::from_bits(VIEWPORT_W_CSS.load(Ordering::Relaxed))
}

pub fn set_viewport_w_css(w: f32) {
    VIEWPORT_W_CSS.store(w.to_bits(), Ordering::Relaxed);
}
