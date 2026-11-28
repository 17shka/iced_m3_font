//! A gallery of the whole Material Symbols catalogue.
//!
//! ```text
//! cargo run --example gallery
//! ```
//!
//! The gallery previews outlines from the original variable fonts. Applications
//! using `Icon` widgets still register only their build-time subset fonts.

use preview::Preview;

use iced::widget::{
    button, checkbox, column, container, row, scrollable, slider, text, text_input, Grid, Row,
};
use iced::{Alignment, Color, Element, Length, Size, Theme};
use iced_m3_font::icons::{outlined, rounded, sharp};
use iced_m3_font::{Grade, Icon, OpticalSize, Style, Weight};

/// Width of one grid cell, in logical pixels.
const CELL: f32 = 128.0;

fn main() -> iced::Result {
    iced::application(Gallery::default, Gallery::update, Gallery::view)
        .title("Material Symbols · iced")
        .theme(Theme::Dark)
        .window_size(Size::new(1120.0, 820.0))
        .antialiasing(true)
        .run()
}

/// The complete catalogue exposed by the library.
fn catalogue(style: Style) -> &'static [(&'static str, Icon)] {
    match style {
        Style::Outlined => outlined::catalogue(),
        Style::Rounded => rounded::catalogue(),
        Style::Sharp => sharp::catalogue(),
    }
}

fn choices<T: Copy + PartialEq>(
    label: &'static str,
    options: &[T],
    selected: T,
    caption: impl Fn(T) -> String,
    change: fn(T) -> Message,
) -> Row<'static, Message> {
    options.iter().copied().fold(
        row![text(label).size(12)]
            .spacing(4)
            .align_y(Alignment::Center),
        |row, option| {
            row.push(
                button(text(caption(option)).size(13))
                    .style(if option == selected {
                        button::primary
                    } else {
                        button::secondary
                    })
                    .on_press(change(option)),
            )
        },
    )
}

#[derive(Debug, Clone)]
enum Message {
    Style(Style),
    Weight(Weight),
    Grade(Grade),
    OpticalSize(OpticalSize),
    Fill(bool),
    Search(String),
    Size(f32),
    Hue(f32),
    Saturation(f32),
    Value(f32),
}

struct Gallery {
    preview: Preview,
    style: Style,
    weight: Weight,
    grade: Grade,
    optical_size: OpticalSize,
    fill: bool,
    query: String,
    size: f32,
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Default for Gallery {
    fn default() -> Self {
        let (style, weight, grade, optical_size, fill) = (
            Style::Outlined,
            Weight::W400,
            Grade::Zero,
            OpticalSize::Opsz24,
            false,
        );
        Self {
            preview: Preview::new(style, weight, grade, optical_size, fill),
            style,
            weight,
            grade,
            optical_size,
            fill,
            query: String::new(),
            size: 64.0,
            hue: 0.0,
            saturation: 0.0,
            value: 90.0,
        }
    }
}

impl Gallery {
    fn update(&mut self, message: Message) {
        match message {
            Message::Style(value) => self.style = value,
            Message::Weight(value) => self.weight = value,
            Message::Grade(value) => self.grade = value,
            Message::OpticalSize(value) => self.optical_size = value,
            Message::Fill(value) => self.fill = value,
            Message::Search(query) => {
                self.query = query;
                return;
            }
            Message::Size(size) => {
                self.size = size;
                return;
            }
            Message::Hue(hue) => {
                self.hue = hue;
                return;
            }
            Message::Saturation(saturation) => {
                self.saturation = saturation;
                return;
            }
            Message::Value(value) => {
                self.value = value;
                return;
            }
        }
        self.preview = Preview::new(
            self.style,
            self.weight,
            self.grade,
            self.optical_size,
            self.fill,
        );
    }

    fn color(&self) -> Color {
        hsv(self.hue, self.saturation / 100.0, self.value / 100.0)
    }

    fn view(&self) -> Element<'_, Message> {
        let color = self.color();
        let needle = self.query.trim().to_lowercase();

        let catalogue = catalogue(self.style);
        let matches: Vec<_> = catalogue
            .iter()
            .filter(|(name, _)| name.contains(&needle))
            .filter(|(_, icon)| !self.fill || icon.is_fillable())
            .copied()
            .collect();

        let size_ctl = row![
            text("Size").size(12),
            slider(12.0..=96.0, self.size, Message::Size).width(Length::Fixed(200.0)),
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
            row![
                choices(
                    "Style",
                    Style::ALL,
                    self.style,
                    |s| format!("{s:?}"),
                    Message::Style
                ),
                choices(
                    "Weight",
                    &[
                        Weight::W100,
                        Weight::W200,
                        Weight::W300,
                        Weight::W400,
                        Weight::W500,
                        Weight::W600,
                        Weight::W700
                    ],
                    self.weight,
                    |w| w.value().to_string(),
                    Message::Weight
                ),
                checkbox(self.fill).label("Fill").on_toggle(Message::Fill)
            ]
            .spacing(16)
            .align_y(Alignment::Center),
            row![
                choices(
                    "Grade",
                    &[Grade::Minus25, Grade::Zero, Grade::Plus25],
                    self.grade,
                    |g| g.value().to_string(),
                    Message::Grade
                ),
                choices(
                    "Optical size",
                    &[
                        OpticalSize::Opsz20,
                        OpticalSize::Opsz24,
                        OpticalSize::Opsz40,
                        OpticalSize::Opsz48
                    ],
                    self.optical_size,
                    |s| s.value().to_string(),
                    Message::OpticalSize
                )
            ]
            .spacing(16),
            row![hue_ctl, saturation_ctl, value_ctl]
                .spacing(16)
                .align_y(Alignment::Center),
        ]
        .spacing(10);

        let cells = matches.iter().map(|(name, icon)| -> Element<'_, Message> {
            container(
                column![
                    self.preview.glyph(*icon, self.size, color),
                    text(*name).size(11)
                ]
                .spacing(6)
                .align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
        });

        let body: Element<'_, Message> = if matches.is_empty() {
            text("No icon matches these filters.").into()
        } else {
            scrollable(Grid::with_children(cells).fluid(CELL).spacing(6))
                .height(Length::Fill)
                .into()
        };

        let count = text(format!("{} of {} icons", matches.len(), catalogue.len())).size(12);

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

mod preview {
    //! Live gallery previews from the original variable font, independent of the baked subset.

    use std::{cell::RefCell, collections::HashMap};

    use iced::widget::canvas::{self, path::Builder, Canvas, Frame, Geometry, Path};
    use iced::{mouse, Color, Element, Point, Rectangle, Renderer, Theme, Vector};
    use iced_m3_font::icons::{outlined, rounded, sharp};
    use iced_m3_font::{Grade, Icon, OpticalSize, Style, Weight};
    use rustybuzz::{ttf_parser::Tag, Face, UnicodeBuffer, Variation};
    use skrifa::instance::{Location, Size};
    use skrifa::outline::{DrawSettings, OutlineGlyphCollection, OutlinePen};
    use skrifa::{FontRef, GlyphId, MetadataProvider};

    use super::Message;

    pub struct Preview {
        face: Face<'static>,
        outlines: OutlineGlyphCollection<'static>,
        location: Location,
        em: f32,
        paths: RefCell<HashMap<char, Option<Path>>>,
    }

    impl Preview {
        pub fn new(
            style: Style,
            weight: Weight,
            grade: Grade,
            optical_size: OpticalSize,
            fill: bool,
        ) -> Self {
            let data = match style {
                Style::Outlined => outlined::SOURCE_FONT,
                Style::Rounded => rounded::SOURCE_FONT,
                Style::Sharp => sharp::SOURCE_FONT,
            };
            let font = FontRef::new(data).expect("invalid Material Symbols source font");
            let mut face = Face::from_slice(data, 0).expect("invalid Material Symbols source font");
            let axes = [
                ("FILL", if fill { 1.0 } else { 0.0 }),
                ("wght", weight.value() as f32),
                ("GRAD", grade.value() as f32),
                ("opsz", optical_size.value() as f32),
            ];
            let location = font.axes().location(axes);
            face.set_variations(&axes.map(|(name, value)| Variation {
                tag: Tag::from_bytes_lossy(name.as_bytes()),
                value,
            }));
            let em = f32::from(font.metrics(Size::unscaled(), &location).units_per_em);
            Self {
                face,
                outlines: font.outline_glyphs(),
                location,
                em,
                paths: RefCell::new(HashMap::new()),
            }
        }

        pub fn glyph<'a>(&'a self, icon: Icon, size: f32, color: Color) -> Element<'a, Message> {
            Canvas::new(Glyph {
                preview: self,
                codepoint: icon.glyph(),
                color,
            })
            .width(size)
            .height(size)
            .into()
        }

        fn glyph_id(&self, codepoint: char) -> Option<GlyphId> {
            // FILL is a conditional GSUB substitution, not just an outline delta.
            let mut buffer = UnicodeBuffer::new();
            buffer.add(codepoint, 0);
            let shaped = rustybuzz::shape(&self.face, &[], buffer);
            let id = shaped.glyph_infos().first()?.glyph_id;
            (id != 0).then(|| GlyphId::new(id))
        }

        fn outline(&self, codepoint: char) -> Option<Path> {
            let glyph = self.outlines.get(self.glyph_id(codepoint)?)?;
            let mut pen = Pen {
                builder: Builder::new(),
                em: self.em,
            };
            glyph
                .draw(
                    DrawSettings::unhinted(Size::unscaled(), &self.location),
                    &mut pen,
                )
                .ok()?;
            Some(pen.builder.build())
        }
    }

    struct Glyph<'a> {
        preview: &'a Preview,
        codepoint: char,
        color: Color,
    }

    impl canvas::Program<Message> for Glyph<'_> {
        type State = ();

        fn draw(
            &self,
            _: &(),
            renderer: &Renderer,
            _: &Theme,
            bounds: Rectangle,
            _: mouse::Cursor,
        ) -> Vec<Geometry> {
            let mut paths = self.preview.paths.borrow_mut();
            let Some(path) = paths
                .entry(self.codepoint)
                .or_insert_with(|| self.preview.outline(self.codepoint))
            else {
                return Vec::new();
            };
            let side = bounds.width.min(bounds.height);
            let mut frame = Frame::new(renderer, bounds.size());
            frame.translate(Vector::new(
                (bounds.width - side) * 0.5,
                (bounds.height - side) * 0.5,
            ));
            frame.scale(side / self.preview.em);
            frame.fill(path, self.color);
            vec![frame.into_geometry()]
        }
    }

    struct Pen {
        builder: Builder,
        em: f32,
    }

    impl Pen {
        fn point(&self, x: f32, y: f32) -> Point {
            // The source icon square extends one em above the font baseline.
            Point::new(x, self.em - y)
        }
    }

    impl OutlinePen for Pen {
        fn move_to(&mut self, x: f32, y: f32) {
            self.builder.move_to(self.point(x, y));
        }
        fn line_to(&mut self, x: f32, y: f32) {
            self.builder.line_to(self.point(x, y));
        }
        fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
            self.builder
                .quadratic_curve_to(self.point(cx, cy), self.point(x, y));
        }
        fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
            self.builder.bezier_curve_to(
                self.point(cx0, cy0),
                self.point(cx1, cy1),
                self.point(x, y),
            );
        }
        fn close(&mut self) {
            self.builder.close();
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn combined_axes_change_home_outline_in_every_style() {
            let home = iced_m3_font::icons::OUTLINED_HOME.glyph();
            for &style in Style::ALL {
                let outline = |weight, grade, size| {
                    Preview::new(style, weight, grade, size, false)
                        .outline(home)
                        .unwrap()
                };
                let base = outline(Weight::W400, Grade::Zero, OpticalSize::Opsz24);
                let changed = outline(Weight::W700, Grade::Minus25, OpticalSize::Opsz48);
                assert!(base.raw().iter().ne(changed.raw().iter()));
            }
        }

        #[test]
        fn favorite_shapes_to_distinct_drawable_fill_alternates() {
            let codepoint = iced_m3_font::icons::OUTLINED_FAVORITE.glyph();
            for &style in Style::ALL {
                let preview = |fill| {
                    Preview::new(style, Weight::W400, Grade::Zero, OpticalSize::Opsz24, fill)
                };
                let base = preview(false);
                let filled = preview(true);
                assert_ne!(base.glyph_id(codepoint), filled.glyph_id(codepoint));
                assert!(base.outline(codepoint).is_some());
                assert!(filled.outline(codepoint).is_some());
            }
        }
    }
}
