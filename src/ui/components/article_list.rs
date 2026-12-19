use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{Grid, container, scrollable, text};
use iced::*;

use crate::content::Article;
use crate::ui::fonts;
use crate::ui::responsive::Viewport;
use crate::ui::styles;
use crate::ui::utils;

use super::article_detail::{ArticleDetail, ArticleDetailMessage};
use super::widgets::article_item::{ArticleItem, ArticleItemMessage};

pub enum ArticleListMessage {
    Open { index: usize },
    Detail(ArticleDetailMessage),
}

enum State {
    Loading,
    Ready(Vec<Article>),
    Failed(String),
}

pub struct ArticleList {
    state: State,
    detail: Option<ArticleDetail>,
}

impl Default for ArticleList {
    fn default() -> Self {
        Self {
            state: State::Loading,
            detail: None,
        }
    }
}

impl ArticleList {
    /// 由 App 在启动时异步加载完文章后调用。
    pub fn set_articles(&mut self, result: std::result::Result<Vec<Article>, String>) {
        self.detail = None;
        self.state = match result {
            Ok(articles) => State::Ready(articles),
            Err(error) => State::Failed(error),
        };
    }

    /// 打开赞助页等其它面板时，关闭当前文章详情。
    pub fn close_detail(&mut self) {
        self.detail = None;
    }

    pub fn update(&mut self, message: ArticleListMessage) {
        match message {
            ArticleListMessage::Open { index } => {
                if let State::Ready(articles) = &self.state
                    && let Some(article) = articles.get(index)
                {
                    self.detail = Some(ArticleDetail::new(article));
                }
            }
            ArticleListMessage::Detail(message) => match message {
                ArticleDetailMessage::Close => {
                    self.detail = None;
                }
                ArticleDetailMessage::LinkClicked(url) => {
                    utils::open_link(&url);
                }
            },
        }
    }

    /// 宽屏 2 列，平板 / 手机 1 列；列表整体纵向滚动，长度不限。
    pub fn view(&self, viewport: Viewport) -> Element<'_, ArticleListMessage> {
        match &self.state {
            State::Loading => placeholder("正在加载文章…".to_string(), viewport),
            State::Failed(error) => placeholder(format!("文章加载失败：{error}"), viewport),
            State::Ready(articles) if articles.is_empty() => {
                placeholder("还没有文章".to_string(), viewport)
            }
            State::Ready(articles) => self.view_grid(articles, viewport),
        }
    }

    /// 打开文章后，由 HomePage 放到文章面板 / 全屏位置。
    pub fn view_detail(&self, viewport: Viewport) -> Option<Element<'_, ArticleListMessage>> {
        self.detail
            .as_ref()
            .map(|detail| detail.view(viewport).map(ArticleListMessage::Detail))
    }

    fn view_grid(
        &self,
        articles: &[Article],
        viewport: Viewport,
    ) -> Element<'_, ArticleListMessage> {
        let gap = viewport.pick(20.0, 12.0, 10.0);
        let padding = viewport.pick(16.0, 14.0, 12.0);
        let columns = if viewport.is_wide() { 2 } else { 1 };

        let grid = Grid::with_children(articles.iter().enumerate().map(|(index, article)| {
            ArticleItem::new(
                article.title.clone(),
                article.summary.clone(),
                article.date.clone(),
                article.cover.clone(),
            )
            .view(viewport)
            .map(move |message| match message {
                ArticleItemMessage::Open => ArticleListMessage::Open { index },
            })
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

fn placeholder(message: String, viewport: Viewport) -> Element<'static, ArticleListMessage> {
    container(
        text(message)
            .font(fonts::BODY)
            .color(Color {
                r: 0.85,
                g: 0.85,
                b: 0.9,
                a: 0.6,
            })
            .size(viewport.pick(16.0, 15.0, 14.0))
            .width(Fill)
            .align_x(Alignment::Center),
    )
    .width(Fill)
    .height(Fill)
    .center_x(Fill)
    .center_y(Fill)
    .into()
}
