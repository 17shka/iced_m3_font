//! A gallery of the whole Material Symbols catalogue.
//!
//! ```text
//! cargo run --example gallery
//! ```
//!
//! This example embeds the complete catalogue, including filled variants, in
//! its subset font. A real application can register a smaller subset instead.

use iced::widget::{column, container, row, scrollable, slider, text, text_input, Grid};
use iced::{Alignment, Color, Element, Length, Size, Theme};
use iced_m3_font::{icons, Icon};

/// The source font has an ascent of 1.1 em and a descent of 0.1 em; 1.2 em
/// centres the 1 em icon square. (The subset font sets ascent to 1 em, which is
/// why [`Icon::text`] uses a line height of 1.0.)
const LINE_HEIGHT: f32 = 1.2;

/// Width of one grid cell, in logical pixels.
const CELL: f32 = 128.0;

fn main() -> iced::Result {
    iced::application(Gallery::default, Gallery::update, Gallery::view)
        .title("Material Symbols · iced")
        .theme(Theme::Dark)
        .font(icons::outlined::FONT)
        .window_size(Size::new(1120.0, 820.0))
        .antialiasing(true)
        .run()
}

/// The complete catalogue exposed by the library.
fn catalogue() -> &'static [(&'static str, Icon)] {
    icons::outlined::catalogue()
}

fn glyph(icon: Icon, size: f32, color: Color) -> Element<'static, Message> {
    icon.size(size)
        .color(color)
        .text()
        .line_height(LINE_HEIGHT)
        .into()
}

#[derive(Debug, Clone)]
enum Message {
    Search(String),
    Size(f32),
    Hue(f32),
    Saturation(f32),
    Value(f32),
}

struct Gallery {
    query: String,
    size: f32,
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            query: String::new(),
            size: 32.0,
            hue: 0.0,
            saturation: 0.0,
            value: 90.0,
        }
    }
}

impl Gallery {
    fn update(&mut self, message: Message) {
        match message {
            Message::Search(query) => self.query = query,
            Message::Size(size) => self.size = size,
            Message::Hue(hue) => self.hue = hue,
            Message::Saturation(saturation) => self.saturation = saturation,
            Message::Value(value) => self.value = value,
        }
    }

    fn color(&self) -> Color {
        hsv(self.hue, self.saturation / 100.0, self.value / 100.0)
    }

    fn view(&self) -> Element<'_, Message> {
        let color = self.color();
        let needle = self.query.trim().to_lowercase();

        let matching_icons: Vec<(&'static str, Icon)> = catalogue()
            .iter()
            .filter(|(name, _)| needle.is_empty() || name.contains(&needle))
            .copied()
            .collect();

        let matches: Vec<(&'static str, Icon, &'static str)> = matching_icons
            .iter()
            .flat_map(|(name, icon)| {
                let outlined = [(*name, icon.outlined(), "outlined")];
                let filled = icon
                    .is_fillable()
                    .then_some((*name, icon.filled(), "filled"));
                outlined.into_iter().chain(filled)
            })
            .collect();

        let size_ctl = row![
            text("Size").size(12),
            slider(12.0..=72.0, self.size, Message::Size).width(Length::Fixed(200.0)),
            container(text(format!("{:.0} px", self.size)).size(13)).width(Length::Fixed(56.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let hue_ctl = row![
            text("Hue").size(12),
            slider(0.0..=360.0, self.hue, Message::Hue).width(Length::Fixed(200.0)),
            container(text(format!("{:.0}°", self.hue)).size(13)).width(Length::Fixed(48.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let saturation_ctl = row![
            text("Saturation").size(12),
            slider(0.0..=100.0, self.saturation, Message::Saturation).width(Length::Fixed(160.0)),
            container(text(format!("{:.0}%", self.saturation)).size(13)).width(Length::Fixed(48.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let value_ctl = row![
            text("Value").size(12),
            slider(0.0..=100.0, self.value, Message::Value).width(Length::Fixed(160.0)),
            container(text(format!("{:.0}%", self.value)).size(13)).width(Length::Fixed(48.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let controls = column![
            row![
                text_input("Search icons…", &self.query)
                    .on_input(Message::Search)
                    .width(Length::Fill),
                size_ctl,
            ]
            .spacing(16)
            .align_y(Alignment::Center),
            row![hue_ctl, saturation_ctl, value_ctl]
                .spacing(16)
                .align_y(Alignment::Center),
        ]
        .spacing(10);

        let cells = matches
            .iter()
            .map(|(name, icon, variant)| -> Element<'_, Message> {
                container(
                    column![
                        glyph(*icon, self.size, color),
                        text(format!("{name} · {variant}")).size(11)
                    ]
                    .spacing(6)
                    .align_x(Alignment::Center),
                )
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into()
            });

        let body: Element<'_, Message> = if matches.is_empty() {
            text(format!("No icon matches «{}»", self.query)).into()
        } else {
            scrollable(Grid::with_children(cells).fluid(CELL).spacing(6))
                .height(Length::Fill)
                .into()
        };

        let count = text(format!(
            "{} variants · {} of {} icons",
            matches.len(),
            matching_icons.len(),
            catalogue().len()
        ))
        .size(12);

        container(
            column![controls, body, count]
                .spacing(16)
                .width(Length::Fill),
        )
        .padding(20)
        .into()
    }
}

/// HSV → RGB. `hue` is in degrees, `saturation` and `value` in `0..=1`.
fn hsv(hue: f32, saturation: f32, value: f32) -> Color {
    let h = hue.rem_euclid(360.0) / 60.0;
    let v = value.clamp(0.0, 1.0);
    let c = v * saturation.clamp(0.0, 1.0);
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    Color::from_rgb(r + m, g + m, b + m)
}
