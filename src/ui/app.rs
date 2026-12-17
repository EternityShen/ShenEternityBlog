use iced::widget::{column, row, text};
use iced::*;

enum AppMessage {}

#[derive(Default)]
struct App {}

impl App {
    fn update(&mut self, message: AppMessage) {
        match message {}
    }

    fn view(&self) -> Element<'_, AppMessage> {
        column![
            row![text("ShenEternityBlog").size(30.0)]
                .height(Fill)
                .align_y(Center)
        ]
        .width(Fill)
        .align_x(Center)
        .into()
    }
}

pub fn run_app() {
    application(App::default, App::update, App::view)
        .run()
        .expect("ShenEternityBlog运行失败")
}
