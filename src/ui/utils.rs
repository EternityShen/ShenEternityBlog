//! 跨平台的小工具。

/// 在浏览器里用新标签页打开链接（`open` crate 只支持桌面端）。
#[cfg(target_arch = "wasm32")]
pub(crate) fn open_link(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target(url, "_blank");
    }
}

/// 在桌面端用系统默认浏览器打开链接。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn open_link(url: &str) {
    let _ = open::that_detached(url);
}
