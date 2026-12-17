use iced::widget::{column, container, row, space};
use iced::*;

use crate::ui::components::about_me::{AboutMe, AboutMeMessage};
use crate::ui::styles;

pub enum HomeMessage {
    AboutMeMessage(AboutMeMessage),
}

pub struct HomePage {
    right_w_szie: f32,
    about_me: AboutMe,
}

impl Default for HomePage {
    fn default() -> Self {
        Self {
            right_w_szie: 400.0,
            about_me: AboutMe::default(),
        }
    }
}

impl HomePage {
    pub fn update(&mut self, message: HomeMessage) {
        match message {
            HomeMessage::AboutMeMessage(msg) => {
                self.about_me.update(msg);
            }
        }
    }

    pub fn view(&self) -> Element<'_, HomeMessage> {
        let right = container(
            column![self.about_me.view().map(HomeMessage::AboutMeMessage)]
                .width(self.right_w_szie)
                .height(Fill),
        )
        .style(styles::container::home_panel);

        let left = column![
            space::horizontal().height(310.0),
            container(column![].width(Fill).height(Fill)).style(styles::container::home_panel)
        ];

        row![right, space::horizontal().width(10.0), left]
            .padding(10.0)
            .into()
    }
}
