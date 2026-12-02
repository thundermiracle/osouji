use objc2::msg_send;
use objc2::runtime::AnyObject;
use tauri::{Runtime, WebviewWindow};

/// Lets a two-finger swipe go back and forward through the window's history, as Safari does.
/// Opening a category adds a history entry (its URL hash), so swiping right returns to the
/// overview and swiping left reopens the category. The swipe follows the trackpad setting
/// "Swipe between pages".
pub fn enable<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    window.with_webview(|webview| {
        // SAFETY: on macOS `inner` is the window's WKWebView, alive for as long as the window,
        // and Tauri runs this closure on the main thread, where WebKit has to be called.
        unsafe {
            let wk_webview: &AnyObject = &*webview.inner().cast::<AnyObject>();
            let _: () = msg_send![wk_webview, setAllowsBackForwardNavigationGestures: true];
        }
    })
}
