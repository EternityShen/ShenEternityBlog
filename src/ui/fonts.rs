//! 全局字体配置。
//!
//! Web 端没有系统字体，只有 iced 通过 `fira-sans` 特性内置的 Fira Sans。
//! 因此 **在 Web 端不要用通用族**（`Family::SansSerif` 等）显式指定字体：
//! cosmic-text 会把通用族解析成 "Open Sans" 这类系统字体名，而浏览器里并不存在，
//! 结果就是整段文字都画不出来（桌面端有系统字体，同样的代码看起来却完全正常）。
//!
//! 需要用自定义字体时，请使用本模块提供的常量，或显式写出 `Family::Name(..)`。

use std::borrow::Cow;

use iced::font::{self, Font};

/// 标题字体：Web 端显式使用内置的 Fira Sans，桌面端使用系统无衬线字体。
#[cfg(target_arch = "wasm32")]
pub const TITLE: Font = Font {
    family: font::Family::Name("Fira Sans"),
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

/// 标题字体：Web 端显式使用内置的 Fira Sans，桌面端使用系统无衬线字体。
#[cfg(not(target_arch = "wasm32"))]
pub const TITLE: Font = Font {
    weight: font::Weight::Bold,
    ..Font::DEFAULT
};

/// 正文字体：Web 端显式使用内置的 Fira Sans，桌面端使用系统无衬线字体。
#[cfg(target_arch = "wasm32")]
pub const BODY: Font = Font {
    family: font::Family::Name("Fira Sans"),
    ..Font::DEFAULT
};

/// 正文字体：Web 端显式使用内置的 Fira Sans，桌面端使用系统无衬线字体。
#[cfg(not(target_arch = "wasm32"))]
pub const BODY: Font = Font { ..Font::DEFAULT };

/// 等宽字体：Web 端没有内置等宽字体，回退到 Fira Sans，避免代码块整段消失。
#[cfg(target_arch = "wasm32")]
pub const MONO: Font = BODY;

/// 等宽字体：桌面端使用系统等宽字体。
#[cfg(not(target_arch = "wasm32"))]
pub const MONO: Font = Font::MONOSPACE;

/// 应用启动时需要额外加载的字体。
///
/// 浏览器里没有任何系统字体，而 iced 内置的 Fira Sans 只有拉丁字形，
/// 中文会整段画不出来。这里随包内置 Noto Sans CJK SC 的子集
/// （GB2312 常用汉字 + 常用标点，约 3 MB），中文通过字体回退显示。
///
/// 如果需要显示 GB2312 之外的生僻字（例如繁体字、地名用字），
/// 需要重新生成 `assets/fonts/NotoSansSC-Regular-gb2312.otf` 的子集。
#[cfg(target_arch = "wasm32")]
pub fn bundled_fonts() -> Vec<Cow<'static, [u8]>> {
    vec![Cow::Borrowed(include_bytes!(
        "../../assets/fonts/NotoSansSC-Regular-gb2312.otf"
    ))]
}

/// 桌面端有系统字体（含 Noto Sans CJK 等中文字体）可用，不需要额外加载。
#[cfg(not(target_arch = "wasm32"))]
pub fn bundled_fonts() -> Vec<Cow<'static, [u8]>> {
    Vec::new()
}
