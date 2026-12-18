use iced::*;

use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Grid, container, scrollable};

use crate::ui::responsive::Viewport;
use crate::ui::styles;

use super::widgets::article_item::{ArticleItem, ArticleItemMessage};

pub enum ArticleListMessage {
    /// 带下标，方便以后把卡片的点击 / 跳转消息路由到具体文章。
    Item {
        index: usize,
        message: ArticleItemMessage,
    },
}

pub struct ArticleList {
    articles: Vec<ArticleItem>,
}

impl Default for ArticleList {
    fn default() -> Self {
        Self::new(
            // 占位卡片：先把 2 列 / 1 列布局跑起来。
            // 接入真实数据时，把这里换成你的文章列表即可。
            (0..7).map(|_| ArticleItem::default()).collect(),
        )
    }
}

impl ArticleList {
    pub fn new(articles: Vec<ArticleItem>) -> Self {
        Self { articles }
    }

    pub fn update(&mut self, message: ArticleListMessage) {
        match message {
            ArticleListMessage::Item { index, message } => {
                if let Some(article) = self.articles.get_mut(index) {
                    article.update(message);
                }
            }
        }
    }

    /// 宽屏 2 列，平板 / 手机 1 列；列表整体纵向滚动，长度不限。
    pub fn view(&self, viewport: Viewport) -> Element<'_, ArticleListMessage> {
        let gap = viewport.pick(20.0, 12.0, 10.0);
        let padding = viewport.pick(16.0, 14.0, 12.0);
        let columns = if viewport.is_wide() { 2 } else { 1 };

        let grid = Grid::with_children(self.articles.iter().enumerate().map(|(index, article)| {
            article
                .view(viewport)
                .map(move |message| ArticleListMessage::Item { index, message })
        }))
        .columns(columns)
        .spacing(gap)
        // 高度按内容（每个卡片自己的高度）计算，交给 scrollable 滚动。
        .height(Length::Shrink);

        scrollable(container(grid).padding(padding).width(Fill))
            // 细一点的滚动条：轨道 8px、滑块 6px、两侧各留 2px
            .direction(Direction::Vertical(
                Scrollbar::default()
                    .width(8.0)
                    .scroller_width(6.0)
                    .margin(2.0),
            ))
            .style(styles::scrollable::article_scrollbar)
            .width(Fill)
            .height(Fill)
            .into()
    }
}
