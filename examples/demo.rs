use iced::widget::{column, row, text};
use iced::{Color, Element, Theme};
use iced_m3_font::icons;

fn main() -> iced::Result {
    iced::application(|| (), |_: &mut (), _: ()| {}, view)
        .title("iced_m3_font demo")
        .theme(Theme::Dark)
        .font(icons::outlined::FONT)
        .font(icons::rounded::FONT)
        .font(icons::sharp::FONT)
        .run()
}

fn view(_: &()) -> Element<'_, ()> {
    column![
        text("Icon options").size(24),
        row![
            column![text("Outlined"), icons::OUTLINED_HOME],
            column![
                text("Rounded, 64 px, weight 300"),
                icons::ROUNDED_SEARCH.wght_300().size(64)
            ],
            column![
                text("Sharp, colored"),
                icons::SHARP_STAR
                    .size(32)
                    .color(Color::from_rgb(1.0, 0.75, 0.0))
            ],
            column![
                text("Filled"),
                icons::OUTLINED_FAVORITE_FILL
                    .size(32)
                    .color(Color::from_rgb(0.95, 0.2, 0.35))
            ],
        ]
        .spacing(28),
        row![
            text("Icons compose with text:"),
            icons::OUTLINED_HOME.size(20),
            text("Home")
        ]
        .spacing(8),
    ]
    .spacing(24)
    .padding(32)
    .into()
}
