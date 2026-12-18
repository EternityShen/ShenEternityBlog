use iced::widget::{container, image, space, stack};
use iced::*;

/// 全屏背景：一张铺满窗口的图片，上面盖一层很淡的深色遮罩。
///
/// 横幅（图片 + 引言）是页面内容的一部分，见 [`crate::ui::components::hero`]，
/// 这里只负责铺底，因此不需要关心断点。
#[derive(Clone)]
pub struct AppBackground {
    bg_image: image::Handle,
}

impl Default for AppBackground {
    fn default() -> Self {
        Self {
            bg_image: image::Handle::from_bytes(
                include_bytes!("../../../assets/background.webp").to_vec(),
            ),
        }
    }
}

impl AppBackground {
    pub fn view<Message: 'static>(&self) -> Element<'static, Message> {
        let bg_image = image(self.bg_image.clone())
            .width(Fill)
            .height(Fill)
            .content_fit(ContentFit::Cover);

        let overlay = container(space::horizontal())
            .width(Fill)
            .height(Fill)
            .style(|_| container::Style {
                background: Some(Background::Color(Color {
                    r: 0.1,
                    g: 0.1,
                    b: 0.1,
                    a: 0.1,
                })),
                ..Default::default()
            });

        stack!(bg_image, overlay).into()
    }
}
