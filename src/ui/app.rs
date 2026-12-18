use iced::widget::{responsive, stack};
use iced::window;
use iced::*;

use crate::content::{self, Article};

use super::components::background::AppBackground;
use super::fonts;
use super::pages::home::{HomeMessage, HomePage};
use super::responsive::Viewport;

enum AppMessage {
    HomePageMessage(HomeMessage),
    ArticlesLoaded(std::result::Result<Vec<Article>, String>),
}

#[derive(Default)]
struct App {
    background: AppBackground,
    home_page: HomePage,
}

impl App {
    /// 启动时立刻开始加载 post/ 下的文章，避免先闪一帧空列表。
    fn boot() -> (Self, Task<AppMessage>) {
        (
            Self::default(),
            Task::perform(content::load_articles(), AppMessage::ArticlesLoaded),
        )
    }

    fn update(&mut self, message: AppMessage) {
        match message {
            AppMessage::HomePageMessage(msg) => {
                self.home_page.update(msg);
            }
            AppMessage::ArticlesLoaded(result) => {
                self.home_page.set_articles(result);
            }
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        // `responsive` 会在每次布局时把当前可用空间传进来：
        // 桌面窗口拖动、浏览器窗口缩放、手机横竖屏切换都会自动重新布局。
        responsive(|size| {
            let viewport = Viewport::new(size);

            let background = self.background.view::<AppMessage>();
            let page = self
                .home_page
                .view(viewport)
                .map(AppMessage::HomePageMessage);

            stack!(background, page).into()
        })
        .into()
    }
}

/// 桌面窗口的初始尺寸与最小尺寸。
///
/// Web 端由 CSS 控制画布大小（见 `index.html` 的 `canvas { width: 100% }`），
/// 设置初始尺寸 / 最小尺寸反而会覆盖 CSS、把手机屏幕撑出横向滚动条，
/// 所以 wasm 目标只使用默认值。
fn window_settings() -> window::Settings {
    #[cfg(target_arch = "wasm32")]
    {
        window::Settings::default()
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        window::Settings {
            size: Size::new(1280.0, 800.0),
            min_size: Some(Size::new(360.0, 480.0)),
            ..window::Settings::default()
        }
    }
}

pub fn run_app() {
    // Web 端需要随包加载中文字体，否则画布上的中文会是空白
    let settings = Settings {
        fonts: fonts::bundled_fonts(),
        ..Settings::default()
    };

    application(App::boot, App::update, App::view)
        .settings(settings)
        .theme(Theme::Dark)
        .window(window_settings())
        .run()
        .expect("ShenEternityBlog运行失败")
}
