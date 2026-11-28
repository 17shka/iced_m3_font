# iced_m3_font

[Material Symbols](https://fonts.google.com/icons) for [iced](https://iced.rs),
subsetted at build time: only used icons are embedded.

```toml
iced = "0.14"
iced_m3_font = "0.1"
```

```rust
use iced_m3_font::{icons, RegisterFonts};

iced::application(new, update, view)
    .register_material_fonts() // all three styles
    .run()

column![icons::OUTLINED_HOME, icons::ROUNDED_SEARCH.wght_300(), icons::SHARP_STAR]
```

`.register_material_styles([Style::Rounded])` registers only the styles drawn.
`.font(icons::rounded::FONT)` does the same for a single style without the trait.

## Styles

| Style | Icon constant | Font and catalogue module |
|---|---|---|
| `outlined` | `icons::OUTLINED_HOME` | `icons::outlined` |
| `rounded` | `icons::ROUNDED_HOME` | `icons::rounded` |
| `sharp` | `icons::SHARP_HOME` | `icons::sharp` |

## Subsetting

The build scans workspace Rust sources for icon constants such as
`icons::OUTLINED_HOME`. Icons it does not detect render blank. To include icons
referenced indirectly, create `icons.txt` beside the workspace `Cargo.toml` (one
name per line, `*` or `all` for the full catalogue), or set:

```sh
ICED_M3_FONT_ICONS="home,menu,search" cargo build
```

`icons::outlined::all()` lists the icons embedded in this build. For dynamic
browsing, `catalogue()` and `find()` expose the full catalogue; register
`SOURCE_FONT` to display icons outside the subset.

## Font options

Icons default to weight 400; weights 100–700 are supported:

```rust
row![icons::OUTLINED_HOME, icons::OUTLINED_HOME.wght_300()]
```

The scanner embeds the variants it sees in direct method chains, so applying a
weight to a local variable alone does not request a new glyph. `ICED_M3_FONT_GRAD`
and `ICED_M3_FONT_OPSZ` are optional build-time settings for the base outlines.

Icons with a filled variant expose both forms:

```rust
icons::OUTLINED_STAR          // unfilled
icons::OUTLINED_STAR_FILL     // filled
icons::OUTLINED_STAR.filled() // filled, for dynamic icon values
```

Referencing either form embeds both glyphs.

## Examples

`cargo run --example demo` for sizing, color and fill;
`cargo run --example gallery` to browse the full catalogue.
