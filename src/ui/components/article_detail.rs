use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{button, column, container, image, markdown, row, scrollable, space, text};
use iced::*;

use crate::content::Article;
use crate::ui::fonts::{BODY, MONO, TITLE};
use crate::ui::responsive::Viewport;
use crate::ui::styles;

const ACCENT: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

const TEXT_COLOR: Color = Color {
    r: 0.92,
    g: 0.92,
    b: 0.96,
    a: 0.85,
};

const MUTED_COLOR: Color = Color {
    r: 0.85,
    g: 0.85,
    b: 0.9,
    a: 0.55,
};

#[derive(Clone)]
pub enum ArticleDetailMessage {
    Close,
    LinkClicked(String),
}

/// 文章详情：左上角返回按钮 + 封面 / 标题 / 日期 / Markdown 正文。
pub struct ArticleDetail {
    title: String,
    date: String,
    summary: String,
    cover: image::Handle,
    items: Vec<markdown::Item>,
}

impl ArticleDetail {
    pub fn new(article: &Article) -> Self {
        Self {
            title: article.title.clone(),
            date: article.date.clone(),
            summary: article.summary.clone(),
            cover: article.cover.clone(),
            items: markdown::parse(&article.markdown).collect(),
        }
    }

    pub fn view(&self, viewport: Viewport) -> Element<'_, ArticleDetailMessage> {
        let back = button(
            text("← 返回")
                .align_y(Center)
                .align_x(Center)
                .font(BODY)
                .size(viewport.pick(14.0, 13.0, 12.0)),
        )
        .on_press(ArticleDetailMessage::Close)
        .style(styles::button::back_button)
        .height(viewport.pick(34.0, 34.0, 38.0))
        .padding(Padding::from([0, 12]));

        let header = row![back, space::horizontal().width(Fill)].width(Fill);

        let cover_height = viewport.pick_short(viewport.pick(200.0, 180.0, 140.0), 110.0);

        let cover = image(self.cover.clone())
            .width(Fill)
            .height(cover_height)
            .content_fit(ContentFit::Cover)
            .border_radius(10.0);

        let title = text(self.title.clone())
            .font(TITLE)
            .color(ACCENT)
            .size(viewport.pick(28.0, 24.0, 20.0))
            .width(Fill);

        let meta = column![
            text(self.date.clone())
                .font(BODY)
                .color(MUTED_COLOR)
                .size(viewport.pick(13.0, 12.0, 11.0)),
            text(self.summary.clone())
                .font(BODY)
                .color(TEXT_COLOR)
                .size(viewport.pick(14.0, 13.0, 12.0))
                .width(Fill),
        ]
        .spacing(4.0)
        .width(Fill);

        let mut settings = markdown::Settings::with_text_size(
            viewport.pick(16.0, 15.0, 14.0),
            markdown::Style::from(Theme::Dark),
        );
        // Web 端必须显式使用内置字体，否则 Markdown 正文会整段消失。
        settings.style.font = BODY;
        settings.style.link_color = ACCENT;
        settings.style.code_block_font = MONO;
        settings.style.inline_code_font = MONO;

        let body = markdown::view(&self.items, settings).map(ArticleDetailMessage::LinkClicked);

        let content = column![cover, title, meta, body]
            .spacing(viewport.pick(12.0, 10.0, 8.0))
            .width(Fill);

        let body = scrollable(content)
            .direction(Direction::Vertical(
                Scrollbar::default()
                    .width(8.0)
                    .scroller_width(6.0)
                    .margin(2.0),
            ))
            .style(styles::scrollable::article_scrollbar)
            .width(Fill)
            .height(Fill);

        container(column![header, body].spacing(10.0).height(Fill))
            .width(Fill)
            .height(Fill)
            .into()
    }
}
