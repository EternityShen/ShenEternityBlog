use iced::widget::{column, stack};
use iced::*;

use super::components::background::AppBackground;
use super::components::top_bar::{TopBar, TopBarMessage};
use super::fonts;
use super::pages::home::{HomeMessage, HomePage};

enum AppMessage {
    TopBarMessage(TopBarMessage),
    HomePageMessage(HomeMessage),
}

#[derive(Default)]
struct App {
    background: AppBackground,
    top_bar: TopBar,
    home_page: HomePage,
}

impl App {
    fn update(&mut self, message: AppMessage) {
        match message {
            AppMessage::TopBarMessage(msg) => {
                self.top_bar.update(msg);
            }
            AppMessage::HomePageMessage(msg) => {
                self.home_page.update(msg);
            }
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        let top_bar = self.top_bar.view().map(AppMessage::TopBarMessage);
        let page = self.home_page.view().map(AppMessage::HomePageMessage);
        let background = self.background.view::<AppMessage>();
        let page = column![top_bar, page];
        stack!(background, page).into()
    }
}

pub fn run_app() {
    // Web 端需要随包加载中文字体，否则画布上的中文会是空白
    let settings = Settings {
        fonts: fonts::bundled_fonts(),
        ..Settings::default()
    };

    application(App::default, App::update, App::view)
        .settings(settings)
        .theme(Theme::Dark)
        .run()
        .expect("ShenEternityBlog运行失败")
}
