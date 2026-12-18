use iced::widget::{container, row};
use iced::*;

use crate::ui::responsive::Viewport;
use crate::ui::styles;

pub enum TopBarMessage {}

/// 顶部栏。高度、内边距都随断点变化，窄屏时更矮更紧凑。
#[derive(Default)]
pub struct TopBar;

impl TopBar {
    pub fn update(&mut self, message: TopBarMessage) {
        match message {}
    }

    pub fn view(&self, viewport: Viewport) -> Element<'_, TopBarMessage> {
        let height = viewport.pick_short(viewport.pick(60.0, 56.0, 52.0), 44.0);
        let padding = viewport.pick(10.0, 10.0, 8.0);

        container(container(row![].height(height).width(Fill)).style(styles::container::top_bar))
            .padding(Padding {
                top: padding,
                right: padding,
                left: padding,
                bottom: 0.0,
            })
            .into()
    }
}
