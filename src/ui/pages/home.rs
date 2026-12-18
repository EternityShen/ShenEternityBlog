use iced::widget::{column, container, row, space};
use iced::*;

use crate::content::Article;
use crate::ui::components::about_me::{AboutMe, AboutMeMessage};
use crate::ui::components::article_list::{ArticleList, ArticleListMessage};
use crate::ui::components::hero::Hero;
use crate::ui::responsive::{SizeClass, Viewport};
use crate::ui::styles;

pub enum HomeMessage {
    AboutMeMessage(AboutMeMessage),
    ArticleListMessage(ArticleListMessage),
}

#[derive(Default)]
pub struct HomePage {
    hero: Hero,
    about_me: AboutMe,
    article_list: ArticleList,
}

impl HomePage {
    /// 由 App 在文章加载完成后调用。
    pub fn set_articles(&mut self, result: std::result::Result<Vec<Article>, String>) {
        self.article_list.set_articles(result);
    }

    pub fn update(&mut self, message: HomeMessage) {
        match message {
            HomeMessage::AboutMeMessage(msg) => {
                self.about_me.update(msg);
            }
            HomeMessage::ArticleListMessage(msg) => {
                self.article_list.update(msg);
            }
        }
    }

    pub fn view(&self, viewport: Viewport) -> Element<'_, HomeMessage> {
        let gap = viewport.pick(10.0, 10.0, 8.0);
        let padding = viewport.pick(10.0, 10.0, 8.0);
        let side_width = match viewport.class() {
            SizeClass::Wide => 400.0,
            _ => (viewport.width() * 0.32).clamp(280.0, 360.0),
        };

        if let Some(detail) = self.article_list.view_detail(viewport) {
            let detail = container(detail.map(HomeMessage::ArticleListMessage))
                .style(styles::container::home_panel)
                .padding(padding)
                .width(Fill)
                .height(Fill);

            // 手机：详情直接占满整个屏幕，隐藏横幅和关于我。
            if viewport.is_compact() {
                return container(detail)
                    .padding(padding)
                    .width(Fill)
                    .height(Fill)
                    .into();
            }

            // 桌面 / 平板：详情替换右侧文章列表，左侧关于我和上方横幅保留。
            let hero = self.hero.view::<HomeMessage>(viewport);
            let about = self
                .about_me
                .view(viewport)
                .map(HomeMessage::AboutMeMessage);

            return row![
                container(column![about].width(side_width).height(Fill))
                    .style(styles::container::home_panel),
                space::horizontal().width(gap),
                column![hero, space::vertical().height(gap), detail]
                    .width(Fill)
                    .height(Fill),
            ]
            .padding(padding)
            .width(Fill)
            .height(Fill)
            .into();
        }

        let hero = self.hero.view::<HomeMessage>(viewport);
        let about = self
            .about_me
            .view(viewport)
            .map(HomeMessage::AboutMeMessage);

        // 文章面板：ArticleList 自带纵向滚动，面板高度由布局决定，
        // 列表再长也只在面板内部滚动。
        let articles = container(
            self.article_list
                .view(viewport)
                .map(HomeMessage::ArticleListMessage),
        )
        .style(styles::container::home_panel)
        .padding(padding)
        .width(Fill)
        .height(Fill);

        if viewport.is_compact() {
            // 手机：单列。横幅 → 关于我卡片 → 文章列表，文章列表占满剩余高度。
            column![
                hero,
                space::vertical().height(gap),
                container(about)
                    .style(styles::container::home_panel)
                    .width(Fill),
                space::vertical().height(gap),
                articles,
            ]
            .padding(padding)
            .width(Fill)
            .height(Fill)
            .into()
        } else {
            // 桌面 / 平板：双列。左侧关于我，右侧横幅 + 文章列表。
            // 侧栏宽度：桌面固定 400，平板按窗口宽度取 32%，并限制在 280~360。
            row![
                container(column![about].width(side_width).height(Fill))
                    .style(styles::container::home_panel),
                space::horizontal().width(gap),
                column![hero, space::vertical().height(gap), articles]
                    .width(Fill)
                    .height(Fill),
            ]
            .padding(padding)
            .width(Fill)
            .height(Fill)
            .into()
        }
    }
}
