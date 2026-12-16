//! `EffectRenderer` - hosts `smearor_commons_fx::gl::Effect`s
//! inside `GLArea` pages of the transition stack.

use crate::effect_session::EffectSession;
use glib::{ControlFlow, Propagation};
use gtk4::prelude::*;
use gtk4::{Align, GLArea};
use gtk4::{Widget, glib};
use smearor_commons_fx::gl::EffectRegistry;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Size;
use std::cell::RefCell;
use std::ffi::CString;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Duration;
use tracing::warn;
use wallpaper_engine_model::EffectParams;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::WallpaperSource;

/// Frame-time jumps above this get clamped (suspend gaps, stalls).
const MAX_DT: Duration = Duration::from_millis(100);

/// `libepoxy` handle (as `usize` for `Sync`) - dlopen'd once;
/// libepoxy exports every GL symbol as a dispatch stub, so `dlsym`
/// resolves them per-name.
static EPOXY: OnceLock<Option<usize>> = OnceLock::new();

/// The `WallpaperSource::Effect` renderer.
///
/// `widget_for` builds a `GLArea` bound to a fresh `EffectSession`
/// from the registry; the transition layer stages it like any page.
/// `set_params` forwards live parameter changes (`SetEffectParams`)
/// into the active effect.
pub struct EffectRenderer {
    /// Name -> effect factory (stock lineup).
    registry: EffectRegistry,
    /// The currently staged session (for `set_params`/pause).
    active: RefCell<Option<Rc<EffectSession>>>,
}

impl EffectRenderer {
    /// Creates the renderer with the stock [`EffectRegistry`].
    pub fn new() -> Self {
        Self {
            registry: EffectRegistry::stock(),
            active: RefCell::new(None),
        }
    }

    /// The `GLArea` page for `item`, or `None` for non-effect
    /// sources and unknown effect names.
    pub fn widget_for(&self, item: &PlaylistItem) -> Option<Widget> {
        let WallpaperSource::Effect { name, params } = &item.source else {
            return None;
        };
        let mut effect = match self.registry.create(name.as_str()) {
            Ok(effect) => effect,
            Err(error) => {
                warn!(%error, effect = %name, "effect not registered - item skipped");
                return None;
            }
        };
        if let Err(error) = effect.set_params(params.as_value()) {
            warn!(%error, effect = %name, "effect params rejected - item skipped");
            return None;
        }
        let session = Rc::new(EffectSession::new(name.as_str().to_owned(), effect));
        let area = GLArea::new();
        area.set_auto_render(false);
        area.set_has_depth_buffer(false);
        area.set_hexpand(true);
        area.set_vexpand(true);
        area.set_halign(Align::Fill);
        area.set_valign(Align::Fill);
        let weak = Rc::downgrade(&session);
        area.connect_render(move |area, _context| {
            let Some(session) = weak.upgrade() else { return Propagation::Proceed };
            Self::on_render(&session, area)
        });
        let weak = Rc::downgrade(&session);
        area.add_tick_callback(move |area, clock| {
            let Some(session) = weak.upgrade() else { return ControlFlow::Break };
            Self::on_tick(&session, area, clock)
        });
        *self.active.borrow_mut() = Some(session);
        Some(area.upcast())
    }

    /// Forwards a live parameter change into the active effect
    /// (including a possibly changed `max_fps` cap).
    pub fn set_params(&self, params: &EffectParams) {
        if let Some(session) = self.active.borrow().as_ref() {
            let mut effect = session.effect.borrow_mut();
            match effect.set_params(params.as_value()) {
                Ok(()) => session.limiter.set_rate(effect.max_fps()),
                Err(error) => warn!(%error, "effect params rejected"),
            }
        }
    }

    /// Pause/resume the active session's tick + render loop.
    pub fn set_paused(&self, paused: bool) {
        if let Some(session) = self.active.borrow().as_ref() {
            session.paused.set(paused);
        }
    }

    /// Drops the active session (suspend teardown / item rebuild).
    pub fn clear(&self) {
        self.active.take();
    }

    /// Frame-clock tick: advances the sim (dt clamped at
    /// [`MAX_DT`]) and queues a render when the `max_fps` limiter
    /// says a frame is due.
    fn on_tick(session: &Rc<EffectSession>, area: &GLArea, _clock: &gtk4::gdk::FrameClock) -> ControlFlow {
        if session.paused.get() {
            session.clock.borrow_mut().reset();
            return glib::ControlFlow::Continue;
        }
        let dt = session.clock.borrow_mut().tick().dt.min(MAX_DT);
        session.effect.borrow_mut().tick(dt, &[]);
        if session.limiter.acquire() {
            area.queue_render();
        }
        ControlFlow::Continue
    }

    /// `render` signal: makes the context current, lazily builds
    /// the `glow` context + `init_gl`, then `render`s the frame.
    fn on_render(session: &Rc<EffectSession>, area: &GLArea) -> Propagation {
        if session.paused.get() {
            return Propagation::Proceed;
        }
        if session.gl.borrow().is_none() {
            area.make_current();
            if let Some(error) = area.error() {
                warn!(%error, "GLArea context failed - effect skipped");
                return Propagation::Proceed;
            }
            let gl = unsafe { glow::Context::from_loader_function(epoxy_symbol) };
            if let Err(error) = session.effect.borrow_mut().init_gl(&gl) {
                warn!(%error, effect = %session.name, "effect init_gl failed - effect skipped");
                return Propagation::Proceed;
            }
            *session.gl.borrow_mut() = Some(gl);
        }
        {
            let gl = session.gl.borrow();
            let Some(gl) = gl.as_ref() else { return Propagation::Proceed };
            let scale = area.scale_factor();
            let viewport = Size::new(Pixels((area.width() * scale) as f64), Pixels((area.height() * scale) as f64));
            session.effect.borrow_mut().render(gl, viewport);
        }
        Propagation::Proceed
    }
}

impl Default for EffectRenderer {
    /// Same as [`EffectRenderer::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// `glXGetProcAddress`-shaped resolver signature (what libepoxy's
/// `epoxy_*GetProcAddress` variables point at).
type GetProcAddress = unsafe extern "C" fn(*const std::ffi::c_char) -> *mut c_void;

/// `glow` loader callback: libepoxy exports its resolvers as
/// function-pointer *variables* (`epoxy_glXGetProcAddress`,
/// `epoxy_eglGetProcAddress`), so `dlsym` yields a `*mut *mut
/// c_void` to dereference. EGL first - the GLArea context on
/// Wayland is EGL.
fn epoxy_symbol(name: &str) -> *const c_void {
    let Some(&handle) = EPOXY.get_or_init(dlopen_epoxy).as_ref() else {
        return std::ptr::null_mut();
    };
    let Ok(name) = CString::new(name) else { return std::ptr::null_mut() };
    for resolver in [c"epoxy_eglGetProcAddress", c"epoxy_glXGetProcAddress"] {
        let slot = unsafe { libc::dlsym(handle as *mut c_void, resolver.as_ptr()) };
        if slot.is_null() {
            continue;
        }
        let resolver_fn: GetProcAddress = unsafe { std::mem::transmute(*(slot as *const *mut c_void)) };
        let symbol = unsafe { resolver_fn(name.as_ptr()) };
        if !symbol.is_null() {
            return symbol;
        }
    }
    std::ptr::null_mut()
}

/// `dlopen`s `libepoxy.so.0`; `None` disables effect rendering.
fn dlopen_epoxy() -> Option<usize> {
    let handle = unsafe { libc::dlopen(c"libepoxy.so.0".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if handle.is_null() {
        warn!("libepoxy.so.0 failed to load - effect rendering disabled");
        return None;
    }
    Some(handle as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoxy_resolves_core_symbols() {
        assert!(!epoxy_symbol("glGetString").is_null(), "glGetString");
        assert!(!epoxy_symbol("glCreateShader").is_null(), "glCreateShader");
        assert!(!epoxy_symbol("glUniform3fv").is_null(), "glUniform3fv");
    }
}
