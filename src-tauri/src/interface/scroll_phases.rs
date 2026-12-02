use std::ptr::NonNull;

use block2::RcBlock;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventPhase};
use tauri::{Runtime, WebviewWindow};

// Read by features/useSwipeNavigation.ts, which names the event SCROLL_PHASE_EVENT.
const BEGAN_SWIPE: &str = "window.dispatchEvent(new CustomEvent('osouji:scroll-phase', \
     { detail: { phase: 'began', swipe: true } }))";
const BEGAN_NO_SWIPE: &str = "window.dispatchEvent(new CustomEvent('osouji:scroll-phase', \
     { detail: { phase: 'began', swipe: false } }))";
const ENDED: &str = "window.dispatchEvent(new CustomEvent('osouji:scroll-phase', \
     { detail: { phase: 'ended' } }))";

/// Tells the page when fingers start scrolling on the trackpad and when they lift, which its
/// wheel events don't say. A two-finger swipe slides the page area alone (WebKit's own back
/// and forward gesture would slide the whole window, sidebar included), and it needs both to
/// follow the fingers like that gesture does: the page can rest halfway while the fingers do,
/// and goes on or springs back when they lift, not when the wheel events stop. "began" also
/// says whether the trackpad setting "Swipe between pages" allows the swipe.
pub fn forward<R: Runtime>(window: &WebviewWindow<R>) {
    let window = window.clone();
    let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: AppKit hands a monitor a valid event, on the main thread.
        let phase = unsafe { event.as_ref() }.phase();
        let script = if phase.contains(NSEventPhase::Began) {
            Some(if NSEvent::isSwipeTrackingFromScrollEventsEnabled() {
                BEGAN_SWIPE
            } else {
                BEGAN_NO_SWIPE
            })
        } else if phase.intersects(NSEventPhase::Ended | NSEventPhase::Cancelled) {
            Some(ENDED)
        } else {
            None
        };
        if let Some(script) = script {
            let _ = window.eval(script);
        }
        // Passed on as it is, so the page still gets the scroll.
        event.as_ptr()
    });
    // SAFETY: the handler returns the event it was given, a valid pointer.
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &handler)
    };
    // Kept for as long as the app runs.
    std::mem::forget(monitor);
}
