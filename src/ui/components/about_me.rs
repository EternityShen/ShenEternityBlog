use iced::widget::{button, column, container, image, row, space, svg, text};
use iced::*;

use crate::ui::{fonts, styles};

/// 在浏览器里用新标签页打开链接（`open` crate 只支持桌面端）。
#[cfg(target_arch = "wasm32")]
fn open_link(url: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target(url, "_blank");
    }
}

/// 在桌面端用系统默认浏览器打开链接。
#[cfg(not(target_arch = "wasm32"))]
fn open_link(url: &str) {
    let _ = open::that_detached(url);
}

#[derive(Debug, Clone)]
pub enum AboutMeMessage {
    OpenLink(String),
}

pub struct AboutMe {
    profile_picture: image::Handle,
    github_icon: svg::Handle,
    name: String,
}

impl Default for AboutMe {
    fn default() -> Self {
        let p_p = image::Handle::from_bytes(
            include_bytes!("../../../assets/profile_picture.jpeg").to_vec(),
        );

        let github_icon =
            svg::Handle::from_memory(include_bytes!("../../../assets/github_icon.svg").to_vec());

        AboutMe {
            profile_picture: p_p,
            github_icon,
            name: "ShenEternity".to_string(),
        }
    }
}

impl AboutMe {
    pub fn update(&mut self, message: AboutMeMessage) {
        match message {
            AboutMeMessage::OpenLink(url) => {
                open_link(&url);
            }
        }
    }

    pub fn view(&self) -> Element<'_, AboutMeMessage> {
        let p_p_image = image(self.profile_picture.clone())
            .width(200.0)
            .height(200.0)
            .border_radius(100.0);

        let name = text(self.name.clone())
            .size(40.0)
            .color(Color {
                r: 0.8,
                g: 0.4,
                b: 0.6,
                a: 1.0,
            })
            .font(fonts::TITLE);

        let github_button = button(svg(self.github_icon.clone()).height(50.0).width(50.0))
            .on_press(AboutMeMessage::OpenLink(
                "https://github.com/EternityShen".to_string(),
            ))
            .style(styles::button::link_button)
            .height(50.0)
            .width(50.0);

        let links = row![
            space::horizontal().width(Fill),
            github_button,
            space::horizontal().width(Fill)
        ]
        .width(Fill)
        .height(50.0)
        .align_y(Center);

        container(
            column![space::vertical().height(100.0), p_p_image, name, links]
                .spacing(20.0)
                .align_x(Center)
                .width(Fill)
                .height(Fill),
        )
        .into()
    }
}
