use glow::Context;
use smearor_commons_fx::gl::Effect;
use smearor_commons_timing::DeltaClock;
use smearor_commons_timing::FrameLimiter;
use std::cell::Cell;
use std::cell::RefCell;

/// One running effect bound to a `GLArea` page.
///
/// Owns the [`Effect`] state machine plus its lazily-created
/// `glow` context; the frame clock drives `tick` + `queue_render`
/// (gated by the `FrameLimiter` on the effect's `max_fps`) while
/// `paused` gates both. Dropping the owning `GLArea` (page retired
/// by the stack, or the surface torn down on suspend) releases the
/// GL context with it.
pub struct EffectSession {
    /// The registered effect name (for warn messages).
    pub name: String,
    /// The effect state machine.
    pub effect: RefCell<Box<dyn Effect>>,
    /// Lazy `glow` context, created inside the first `render`
    /// signal (the GLArea's context must be current).
    pub gl: RefCell<Option<Context>>,
    /// Wall-clock delta source for `tick` (reset while paused so
    /// resume does not see a giant first `dt`).
    pub clock: RefCell<DeltaClock>,
    /// Render-rate gate on the effect's `max_fps`.
    pub limiter: FrameLimiter,
    /// `PlaybackState::Paused` freezes tick + render.
    pub paused: Cell<bool>,
}

impl EffectSession {
    /// Wraps `effect` with fresh timing state.
    pub fn new(name: String, effect: Box<dyn Effect>) -> Self {
        let limiter = FrameLimiter::new(effect.max_fps());
        Self {
            name,
            effect: RefCell::new(effect),
            gl: RefCell::new(None),
            clock: RefCell::new(DeltaClock::new()),
            limiter,
            paused: Cell::new(false),
        }
    }
}
