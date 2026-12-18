//! 响应式布局：断点与尺寸选择。
//!
//! 界面**不保存窗口大小**，而是在 [`iced::widget::responsive`] 的闭包里拿到
//! 当前可用空间，再通过 [`Viewport`] 选择具体尺寸。这样桌面窗口拖动、
//! 浏览器窗口缩放、手机横竖屏切换都会自动重新布局，不需要额外的 resize 订阅。
//!
//! 断点按宽度划分：
//!
//! | 断点 | 宽度 | 典型设备 |
//! | --- | --- | --- |
//! | [`SizeClass::Compact`] | `< 640` | 手机竖屏 |
//! | [`SizeClass::Medium`] | `640 ~ 1024` | 平板、较小的桌面窗口 |
//! | [`SizeClass::Wide`] | `>= 1024` | 桌面 |
//!
//! 高度小于 [`SHORT_MAX_HEIGHT`] 的窗口（例如手机横屏）也会走 `Medium`
//! 布局，并且各组件通过 [`Viewport::pick_short`] 压缩纵向尺寸。
//!
//! 新增界面时请沿用这里的模式：不要在组件里写死像素值，而是用
//! [`Viewport::pick`] / [`Viewport::pick_short`] 取值。

use iced::Size;

/// 宽度小于该值时使用单列（手机）布局。
pub const COMPACT_MAX_WIDTH: f32 = 640.0;
/// 宽度小于该值时使用窄双列（平板 / 小窗口）布局。
pub const MEDIUM_MAX_WIDTH: f32 = 1024.0;
/// 高度小于该值时视为“矮窗口”（横屏手机），压缩纵向间距。
pub const SHORT_MAX_HEIGHT: f32 = 560.0;

/// 当前窗口的布局断点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeClass {
    /// 手机竖屏：单列布局。
    Compact,
    /// 平板或较窄的桌面窗口：双列布局，侧栏更窄。
    Medium,
    /// 桌面：完整双列布局。
    Wide,
}

impl SizeClass {
    /// 根据可用空间计算断点。
    pub fn from_size(size: Size) -> Self {
        if size.width < COMPACT_MAX_WIDTH {
            Self::Compact
        } else if size.width < MEDIUM_MAX_WIDTH || size.height < SHORT_MAX_HEIGHT {
            Self::Medium
        } else {
            Self::Wide
        }
    }
}

/// 一次布局中拿到的窗口尺寸，以及由它推导出的断点。
///
/// 由 [`iced::widget::responsive`] 在布局阶段构造，不要存进应用状态。
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    size: Size,
    class: SizeClass,
}

impl Viewport {
    /// 根据 `responsive` 闭包收到的可用空间创建。
    pub fn new(size: Size) -> Self {
        Self {
            size,
            class: SizeClass::from_size(size),
        }
    }

    /// 当前可用宽度（逻辑像素）。
    pub fn width(self) -> f32 {
        self.size.width
    }

    /// 当前可用高度（逻辑像素）。
    pub fn height(self) -> f32 {
        self.size.height
    }

    /// 当前断点。
    pub fn class(self) -> SizeClass {
        self.class
    }

    /// 是否为手机竖屏布局。
    pub fn is_compact(self) -> bool {
        self.class == SizeClass::Compact
    }

    /// 是否为桌面布局（宽屏）。
    pub fn is_wide(self) -> bool {
        self.class == SizeClass::Wide
    }

    /// 按断点选值：`pick(宽屏, 中屏, 窄屏)`。
    ///
    /// 新增尺寸时优先用它，而不是写 `if is_compact()`，这样以后加断点
    /// 只需要改这一处。
    pub fn pick(self, wide: f32, medium: f32, compact: f32) -> f32 {
        match self.class {
            SizeClass::Wide => wide,
            SizeClass::Medium => medium,
            SizeClass::Compact => compact,
        }
    }

    /// 窗口偏矮时取更小的值，用于压缩纵向间距。
    pub fn pick_short(self, normal: f32, short: f32) -> f32 {
        if self.height() < SHORT_MAX_HEIGHT {
            short
        } else {
            normal
        }
    }
}
