use iced::widget::{container, row};
use iced::*;

use crate::ui::styles;

pub enum TopBarMessage {}

pub struct TopBar {
    height: f32,
}

impl Default for TopBar {
    fn default() -> Self {
        Self { height: 60.0 }
    }
}

impl TopBar {
    pub fn update(&mut self, message: TopBarMessage) {
        match message {}
    }

    pub fn view(&self) -> Element<'_, TopBarMessage> {
        container(
            container(row![].height(self.height).width(Fill)).style(styles::container::top_bar),
        )
        .padding(Padding {
            top: 10.0,
            right: 10.0,
            left: 10.0,
            bottom: 0.0,
        })
        .into()
    }
}
