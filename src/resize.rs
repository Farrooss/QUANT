//! Window sizes of both layouts and the edges that change them.
//!
//! QUANT draws its own frame, so Windows finds no border to grab. The hook below
//! reports one. Windows then runs the resize itself, with its own cursors, limits
//! and snapping, and every step is drawn before the next one starts.
use super::*;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        HiDpi::GetDpiForWindow,
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
    },
};

/// An edge is being dragged. Nothing is written to disk until it is released.
pub static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Width of the edge that can be grabbed, in points.
pub const EDGE: i32 = 6;

/// Smallest and largest window. Compact stays one narrow column that fits beside
/// a game. Expanded always has room for two columns of tools.
pub fn limits(compact: bool) -> (Vec2, Vec2) {
    if compact {
        (vec2(476., 300.), vec2(560., 760.))
    } else {
        (vec2(820., 480.), Vec2::INFINITY)
    }
}
pub fn fit(compact: bool, size: impl Into<Vec2>) -> Vec2 {
    let (min, max) = limits(compact);
    size.into().max(min).min(max)
}
/// Which edge or corner of a window the point is on. None is the inside.
fn edge(size: (i32, i32), x: i32, y: i32, grip: i32) -> Option<u32> {
    let side = |v, len| {
        if v < grip {
            0
        } else if v >= len - grip {
            2
        } else {
            1
        }
    };
    Some(match (side(x, size.0), side(y, size.1)) {
        (0, 0) => HTTOPLEFT,
        (1, 0) => HTTOP,
        (2, 0) => HTTOPRIGHT,
        (0, 1) => HTLEFT,
        (2, 1) => HTRIGHT,
        (0, 2) => HTBOTTOMLEFT,
        (1, 2) => HTBOTTOM,
        (2, 2) => HTBOTTOMRIGHT,
        _ => return None,
    })
}
unsafe extern "system" fn hook(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    unsafe {
        match msg {
            WM_NCHITTEST if IsZoomed(h) == 0 => {
                let mut r = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                GetWindowRect(h, &mut r);
                // Signed: a monitor to the left has negative coordinates.
                let (x, y) = (l as i16 as i32, (l >> 16) as i16 as i32);
                let grip = EDGE * GetDpiForWindow(h) as i32 / 96;
                let size = (r.right - r.left, r.bottom - r.top);
                if let Some(hit) = edge(size, x - r.left, y - r.top, grip) {
                    return hit as LRESULT;
                }
            }
            // Windows may only propose sizes during a drag and apply the last one
            // on release. Applying each one draws it before the next arrives.
            WM_SIZING => {
                let r = *(l as *const RECT);
                SetWindowPos(
                    h,
                    std::ptr::null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            WM_ENTERSIZEMOVE => ACTIVE.store(true, SeqCst),
            WM_EXITSIZEMOVE => {
                ACTIVE.store(false, SeqCst);
                // One more frame saves the final size and position.
                (*(data as *const Context)).request_repaint();
            }
            WM_NCDESTROY => {
                ACTIVE.store(false, SeqCst);
                RemoveWindowSubclass(h, Some(hook), id);
                drop(Box::from_raw(data as *mut Context));
            }
            _ => {}
        }
        DefSubclassProc(h, msg, w, l)
    }
}
/// Makes the edges of the window draggable. Call it on the window's own thread.
pub fn attach(hwnd: isize, ctx: &Context) {
    let data = Box::into_raw(Box::new(ctx.clone()));
    unsafe {
        if SetWindowSubclass(hwnd as _, Some(hook), 1, data as usize) == 0 {
            drop(Box::from_raw(data));
        }
    }
}
impl App {
    /// Hands the limits to Windows after a mode or scale change.
    pub(super) fn limit_window(&mut self, ctx: &Context) {
        let now = (self.p.compact, ctx.pixels_per_point());
        if self.limits == Some(now) {
            return;
        }
        self.limits = Some(now);
        let (min, max) = limits(self.p.compact);
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(min));
        ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(max));
        // Maximizing would leave Compact stuck at its limit in a corner.
        ctx.send_viewport_cmd(ViewportCommand::EnableButtons {
            close: true,
            minimized: true,
            maximize: !self.p.compact,
        });
    }
}

#[test]
fn both_modes_keep_their_purpose() {
    let (_, compact) = limits(true);
    let (expanded, _) = limits(false);
    assert!(compact.x < 580. && expanded.x > compact.x);
    // Old or damaged preferences are brought back into range.
    assert_eq!(fit(false, [476., 300.]), expanded);
    assert_eq!(fit(false, [1300., 900.]), vec2(1300., 900.));
    assert_eq!(fit(true, [2000., 2000.]), compact);
}
#[test]
fn every_edge_and_corner_can_be_grabbed() {
    for (x, y, hit) in [
        (0, 0, Some(HTTOPLEFT)),
        (50, 5, Some(HTTOP)),
        (99, 0, Some(HTTOPRIGHT)),
        (5, 40, Some(HTLEFT)),
        (94, 40, Some(HTRIGHT)),
        (0, 79, Some(HTBOTTOMLEFT)),
        (50, 74, Some(HTBOTTOM)),
        (99, 79, Some(HTBOTTOMRIGHT)),
        (6, 6, None),
        (93, 73, None),
    ] {
        assert_eq!(edge((100, 80), x, y, 6), hit, "{x} {y}");
    }
}
