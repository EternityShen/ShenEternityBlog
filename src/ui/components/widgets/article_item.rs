use iced::*;

use iced::widget::{container, space};

use crate::ui::responsive::Viewport;
use crate::ui::styles;

pub enum ArticleItemMessage {}

#[derive(Default)]
pub struct ArticleItem {}

impl ArticleItem {
    pub fn update(&mut self, message: ArticleItemMessage) {
        match message {}
    }

    pub fn view(&self, viewport: Viewport) -> Element<'_, ArticleItemMessage> {
        let height = viewport.pick(280.0, 270.0, 200.0);

        container(space::horizontal())
            .width(Fill)
            .height(height)
            .style(styles::container::article_card)
            .into()
    }
}
