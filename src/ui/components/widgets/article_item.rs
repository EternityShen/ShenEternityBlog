use iced::widget::{button, column, container, image, row, space, text};
use iced::*;

use crate::ui::fonts::{BODY, TITLE};
use crate::ui::responsive::Viewport;
use crate::ui::styles;

const TITLE_COLOR: Color = Color {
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
pub enum ArticleItemMessage {
    Open,
}

/// 一篇文章的卡片：左边封面，右边标题 / 摘要 / 日期和「查看」按钮。
pub struct ArticleItem {
    title: String,
    summary: String,
    date: String,
    image: image::Handle,
}

impl ArticleItem {
    pub fn new(title: String, summary: String, date: String, image: image::Handle) -> Self {
        Self {
            title,
            summary,
            date,
            image,
        }
    }

    /// 返回 `'static` 的 Element：卡片数据在 view 里克隆一份，
    /// 这样 ArticleList 可以按需构造临时卡片，不用长期保存 UI 结构。
    pub fn view(&self, viewport: Viewport) -> Element<'static, ArticleItemMessage> {
        let height = viewport.pick(280.0, 270.0, 200.0);
        let image_width = viewport.pick(310.0, 210.0, 150.0);
        let padding = viewport.pick(10.0, 8.0, 8.0);
        let gap = viewport.pick(10.0, 8.0, 8.0);

        let cover = image(self.image.clone())
            .width(image_width)
            .height(Fill)
            .content_fit(ContentFit::Cover)
            .border_radius(8.0);

        let title = text(self.title.clone())
            .font(TITLE)
            .color(TITLE_COLOR)
            .size(viewport.pick(40.0, 30.0, 20.0))
            .width(Fill);

        let summary = text(self.summary.clone())
            .font(BODY)
            .color(TEXT_COLOR)
            .size(viewport.pick(30.0, 26.0, 20.0))
            .width(Fill);

        let date = text(self.date.clone())
            .font(BODY)
            .color(MUTED_COLOR)
            .size(viewport.pick(30.0, 26.0, 20.0));

        let data = column![title, summary, date].spacing(4.0).width(Fill);

        let button = button(
            text("查看")
                .font(BODY)
                .align_x(Center)
                .align_y(Center)
                .size(viewport.pick(13.0, 12.0, 12.0)),
        )
        .on_press(ArticleItemMessage::Open)
        .style(styles::button::article_button)
        .height(viewport.pick(34.0, 34.0, 38.0))
        .padding(Padding::from([0, 14]));

        // 用 Fill 占位把按钮推到底部，卡片再高也不会悬在中间。
        let right = column![data, space::vertical().height(Fill), button]
            .spacing(6.0)
            .width(Fill)
            .height(Fill)
            .padding(Padding::from([4, 4]));

        let content = row![cover, right].spacing(gap).width(Fill).height(Fill);

        container(content)
            .width(Fill)
            .height(height)
            .padding(padding)
            .style(styles::container::article_card)
            .into()
    }
}
