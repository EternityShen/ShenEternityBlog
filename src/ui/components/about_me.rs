use iced::widget::{button, column, container, image, row, space, svg, text};
use iced::*;

use crate::ui::responsive::Viewport;
use crate::ui::{fonts, styles, utils};

const NAME_COLOR: Color = Color {
    r: 0.8,
    g: 0.4,
    b: 0.6,
    a: 1.0,
};

const GITHUB_URL: &str = "https://github.com/EternityShen";

#[derive(Debug, Clone)]
pub enum AboutMeMessage {
    OpenLink(String),
    OpenSponsor,
}

pub struct AboutMe {
    profile_picture: image::Handle,
    github_icon: svg::Handle,
    sponsor_icon: svg::Handle,
    name: String,
}

impl Default for AboutMe {
    fn default() -> Self {
        let p_p = image::Handle::from_bytes(
            include_bytes!("../../../assets/profile_picture.jpeg").to_vec(),
        );

        let github_icon =
            svg::Handle::from_memory(include_bytes!("../../../assets/github_icon.svg").to_vec());

        let sponsor_icon =
            svg::Handle::from_memory(include_bytes!("../../../assets/sponsor_icon.svg").to_vec());

        AboutMe {
            profile_picture: p_p,
            github_icon,
            sponsor_icon,
            name: "ShenEternity".to_string(),
        }
    }
}

impl AboutMe {
    pub fn update(&mut self, message: AboutMeMessage) {
        match message {
            AboutMeMessage::OpenLink(url) => {
                utils::open_link(&url);
            }
            AboutMeMessage::OpenSponsor => {}
        }
    }

    pub fn view(&self, viewport: Viewport) -> Element<'_, AboutMeMessage> {
        if viewport.is_compact() {
            self.view_card(viewport)
        } else {
            self.view_profile(viewport)
        }
    }

    /// 手机布局：头像在左，名字和图标在右的横向卡片，尽量少占纵向空间。
    fn view_card(&self, viewport: Viewport) -> Element<'_, AboutMeMessage> {
        let avatar = viewport.pick_short(80.0, 64.0);
        let name_size = viewport.pick_short(24.0, 20.0);
        let icon = viewport.pick_short(40.0, 34.0);
        let spacing = viewport.pick_short(14.0, 10.0);
        let padding = viewport.pick_short(16.0, 12.0);

        let avatar = image(self.profile_picture.clone())
            .width(avatar)
            .height(avatar)
            .border_radius(avatar / 2.0)
            .content_fit(ContentFit::Cover);

        let links = row![self.github_button(icon), self.sponsor_button(icon)]
            .spacing(8.0)
            .align_y(Alignment::Center);

        let info = column![
            text(self.name.clone())
                .size(name_size)
                .color(NAME_COLOR)
                .font(fonts::TITLE),
            links,
        ]
        .spacing(8.0)
        .align_x(Alignment::Start);

        container(
            row![avatar, info, space::horizontal().width(Fill)]
                .spacing(spacing)
                .padding(padding)
                .width(Fill)
                .align_y(Alignment::Center),
        )
        .width(Fill)
        .into()
    }

    /// 桌面 / 平板布局：纵向居中，头像、名字、图标依次排列。
    fn view_profile(&self, viewport: Viewport) -> Element<'_, AboutMeMessage> {
        let avatar = viewport.pick_short(viewport.pick(200.0, 150.0, 120.0), 96.0);
        let name_size = viewport.pick_short(viewport.pick(40.0, 32.0, 26.0), 24.0);
        let icon = viewport.pick_short(viewport.pick(50.0, 44.0, 40.0), 36.0);
        let top_space = viewport.pick_short(viewport.pick(100.0, 60.0, 24.0), 8.0);
        let spacing = viewport.pick_short(viewport.pick(20.0, 16.0, 12.0), 8.0);

        let p_p_image = image(self.profile_picture.clone())
            .width(avatar)
            .height(avatar)
            .border_radius(avatar / 2.0);

        let name = text(self.name.clone())
            .size(name_size)
            .color(NAME_COLOR)
            .font(fonts::TITLE);

        let links = row![
            space::horizontal().width(Fill),
            self.github_button(icon),
            space::horizontal().width(8.0),
            self.sponsor_button(icon),
            space::horizontal().width(Fill)
        ]
        .width(Fill)
        .height(icon)
        .align_y(Center);

        container(
            column![space::vertical().height(top_space), p_p_image, name, links]
                .spacing(spacing)
                .align_x(Center)
                .width(Fill)
                .height(Fill),
        )
        .into()
    }

    fn github_button(&self, size: f32) -> Element<'_, AboutMeMessage> {
        button(svg(self.github_icon.clone()).height(size).width(size))
            .on_press(AboutMeMessage::OpenLink(GITHUB_URL.to_string()))
            .style(styles::button::link_button)
            .height(size)
            .width(size)
            .into()
    }

    fn sponsor_button(&self, size: f32) -> Element<'_, AboutMeMessage> {
        button(svg(self.sponsor_icon.clone()).height(size).width(size))
            .on_press(AboutMeMessage::OpenSponsor)
            .style(styles::button::link_button)
            .height(size)
            .width(size)
            .into()
    }
}
