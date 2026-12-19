use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{button, column, container, image, row, scrollable, space, text};
use iced::*;

use crate::ui::fonts::{BODY, TITLE};
use crate::ui::responsive::Viewport;
use crate::ui::styles;

const ACCENT: Color = Color {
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

#[derive(Clone)]
pub enum SponsorMessage {
    Close,
}

/// 赞助页：左上角返回 + 微信 / 支付宝二维码。
pub struct Sponsor {
    wechat: image::Handle,
    alipay: image::Handle,
}

impl Default for Sponsor {
    fn default() -> Self {
        Self {
            wechat: image::Handle::from_bytes(
                include_bytes!("../../../assets/zz_wechat.png").to_vec(),
            ),
            alipay: image::Handle::from_bytes(
                include_bytes!("../../../assets/zz_zfb.jpg").to_vec(),
            ),
        }
    }
}

impl Sponsor {
    pub fn view(&self, viewport: Viewport) -> Element<'_, SponsorMessage> {
        let back = button(
            text("← 返回")
                .align_x(Center)
                .align_y(Center)
                .font(BODY)
                .size(viewport.pick(14.0, 13.0, 12.0)),
        )
        .on_press(SponsorMessage::Close)
        .style(styles::button::back_button)
        .height(viewport.pick(34.0, 34.0, 38.0))
        .padding(Padding::from([0, 12]));

        let header = row![back, space::horizontal().width(Fill)].width(Fill);

        let qr_height = viewport.pick(340.0, 320.0, 300.0);
        // 微信码是正方形，支付宝码是 1080×1620 的竖图，按比例给宽度，
        // 用 Contain 保证二维码不被裁掉。
        let wechat_width = qr_height;
        let alipay_width = qr_height * 1080.0 / 1620.0;

        let wechat = self.qr_card("微信支付", &self.wechat, wechat_width, qr_height, viewport);
        let alipay = self.qr_card("支付宝", &self.alipay, alipay_width, qr_height, viewport);

        let gap = viewport.pick(24.0, 20.0, 16.0);

        let cards: Element<'_, SponsorMessage> = if viewport.is_wide() {
            row![wechat, alipay]
                .spacing(gap)
                .align_y(Alignment::Start)
                .into()
        } else {
            column![wechat, alipay]
                .spacing(gap)
                .align_x(Alignment::Center)
                .into()
        };

        let title = text("赞助")
            .font(TITLE)
            .color(ACCENT)
            .size(viewport.pick(30.0, 26.0, 22.0));

        let subtitle = text("如果这个博客对你有帮助，欢迎请我喝杯咖啡。")
            .font(BODY)
            .color(TEXT_COLOR)
            .size(viewport.pick(15.0, 14.0, 13.0))
            .width(Fill)
            .align_x(Alignment::Center);

        let content = column![title, subtitle, cards]
            .spacing(viewport.pick(18.0, 16.0, 14.0))
            .align_x(Alignment::Center)
            .width(Fill);

        let body = scrollable(
            container(content)
                .padding(Padding::from([8, 4]))
                .width(Fill),
        )
        .direction(Direction::Vertical(
            Scrollbar::default()
                .width(8.0)
                .scroller_width(6.0)
                .margin(2.0),
        ))
        .style(styles::scrollable::article_scrollbar)
        .width(Fill)
        .height(Fill);

        container(column![header, body].spacing(10.0).height(Fill))
            .width(Fill)
            .height(Fill)
            .into()
    }

    fn qr_card(
        &self,
        label: &str,
        handle: &image::Handle,
        width: f32,
        height: f32,
        viewport: Viewport,
    ) -> Element<'_, SponsorMessage> {
        let qr = image(handle.clone())
            .width(width)
            .height(height)
            .content_fit(ContentFit::Contain);

        let card = container(qr).padding(10).style(styles::container::qr_code);

        column![
            card,
            text(label.to_string())
                .font(BODY)
                .color(TEXT_COLOR)
                .size(viewport.pick(14.0, 13.0, 13.0)),
        ]
        .spacing(8.0)
        .align_x(Alignment::Center)
        .into()
    }
}
