# iced_m3_font

[Material Symbols](https://fonts.google.com/icons) for [iced](https://iced.rs),
subsetted at build time: only used icons are embedded.

```toml
iced = "0.14"
iced_m3_font = "0.1"
```

```rust
use iced::widget::column;
use iced_m3_font::icons;

column![icons::OUTLINED_HOME, icons::ROUNDED_SEARCH.wght_300(), icons::SHARP_STAR]
```

Register one font per style used. For the three icons above:

```rust
iced::application(new, update, view)
    .font(icons::outlined::FONT)
    .font(icons::rounded::FONT)
    .font(icons::sharp::FONT)
    .run()
```

Icons also convert directly to `Text` and `Element`; `.color(color)` sets a custom color.

## Styles

Outlined, Rounded, and Sharp are always available; no Cargo features are needed.

| Style | Icon constant | Font and catalogue module |
|---|---|---|
| `outlined` | `icons::OUTLINED_HOME` | `icons::outlined` |
| `rounded` | `icons::ROUNDED_HOME` | `icons::rounded` |
| `sharp` | `icons::SHARP_HOME` | `icons::sharp` |


## Subsetting

The build scans workspace Rust sources for icon constants such as
`icons::OUTLINED_HOME`. All constants exist, but icons not detected by the scan render
blank. To include icons referenced indirectly, create `icons.txt` beside the
workspace `Cargo.toml` (one name per line), or set:

```sh
ICED_M3_FONT_ICONS="home,menu,search" cargo build
```

Use `*` or `all` in `icons.txt` to include the full catalogue. `icons::outlined::all()`
lists the icons embedded in this build. If no icons are detected, the full font
is embedded and a warning is printed.

For dynamic browsing, `icons::outlined::catalogue()` and `find()` expose the
full catalogue. Register `icons::outlined::SOURCE_FONT` to display icons not
included in the subset; normal applications should use `icons::outlined::FONT`.

## Font options

Icons default to weight 400. To use a different weight, call the weight
method directly on the icon constant:

```rust
row![icons::OUTLINED_HOME, icons::OUTLINED_HOME.wght_300()]
```

Weights 100 through 700 are supported in steps of 100. The build scanner
embeds the variants it sees in direct method chains. Applying a weight to a
local variable alone won't request a new glyph; if the variant isn't embedded,
that icon renders at its default weight.

`ICED_M3_FONT_GRAD` (−50–200) and `ICED_M3_FONT_OPSZ` (20–48) remain
optional build-time settings for the base outlines.

Icons with a filled variant expose both forms as constants and methods:

```rust
icons::OUTLINED_STAR          // unfilled
icons::OUTLINED_STAR_FILL     // filled
icons::OUTLINED_STAR.filled() // filled, useful for dynamic icon values
icons::OUTLINED_STAR_FILL.unfilled()
```

Referencing either form embeds both glyphs in the subset font. The base
constant is always unfilled; the `_FILL` constant explicitly selects
the filled shape.

## Examples

Run `cargo run --example demo` for icon sizing, color and fill, or
`cargo run --example gallery` to browse and search the full catalogue.


## License

This crate is MIT OR Apache-2.0. Material Symbols fonts are under
[Apache 2.0](https://github.com/google/material-design-icons/blob/master/LICENSE);
the icons are [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
