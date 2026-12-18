use iced::widget::container::Style;
use iced::{Background, Border, Color, Shadow, Theme};

pub fn home_panel(_theme: &Theme) -> Style {
    Style {
        text_color: None,
        background: Some(Background::Color(Color {
            r: 0.8,
            g: 0.8,
            b: 0.8,
            a: 0.05,
        })),
        border: Border {
            color: Color {
                r: 0.8,
                g: 0.8,
                b: 0.8,
                a: 0.1,
            },
            width: 5.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

pub fn top_bar(_theme: &Theme) -> Style {
    Style {
        text_color: None,
        background: Some(Background::Color(Color {
            r: 0.8,
            g: 0.8,
            b: 0.8,
            a: 0.06,
        })),
        border: Border {
            color: Color {
                r: 0.8,
                g: 0.8,
                b: 0.8,
                a: 0.1,
            },
            width: 0.5,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

pub fn article_card(_theme: &Theme) -> Style {
    Style {
        text_color: None,
        background: Some(Background::Color(Color {
            r: 0.8,
            g: 0.8,
            b: 0.8,
            a: 0.1,
        })),
        border: Border {
            color: Color {
                r: 0.8,
                g: 0.8,
                b: 0.8,
                a: 0.18,
            },
            width: 1.5,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}
