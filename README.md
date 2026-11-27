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

column![icons::HOME, icons::SEARCH.size(32), icons::STAR_FILL]
```

Register the font once with `.font(icons::FONT)`. Icons also convert directly
to `Text` and `Element`; `.color(color)` sets a custom color.

## Styles

`outlined` is enabled by default. Enable other styles as needed:

| Feature | Module |
|---|---|
| `outlined` | `icons::outlined` |
| `rounded` | `icons::rounded` |
| `sharp` | `icons::sharp` |

```toml
iced_m3_font = { git = "https://github.com/17shka/iced_m3_font", version = "0.1", features = ["all"] }
```

Each style has its own font. `icons::HOME` aliases the first enabled style;
use `icons::rounded::HOME` to select one explicitly. Register every enabled
font with `iced_m3_font::fonts()` when using multiple styles.

## Subsetting

The build scans workspace Rust sources for icon constants such as
`icons::HOME`. All constants exist, but icons not detected by the scan render
blank. To include icons referenced indirectly, create `icons.txt` beside the
workspace `Cargo.toml` (one name per line), or set:

```sh
ICED_M3_FONT_ICONS="home,menu,search" cargo build
```

Use `*` or `all` in `icons.txt` to include the full catalogue. `icons::all()`
lists the icons embedded in this build. If no icons are detected, the full font
is embedded and a warning is printed.

For dynamic browsing, `icons::outlined::catalogue()` and `find()` expose the
full catalogue. Register `icons::outlined::SOURCE_FONT` to display icons not
included in the subset; normal applications should use `icons::FONT`.

## Font options

`GRAD`, `OPSZ` and `WGHT` are baked into the font at build time. Set these
variables to customize the outlines (`WGHT`: 100–700, `OPSZ`: 20–48,
`GRAD`: −50–200):

```sh
ICED_M3_FONT_WGHT=300 cargo build --release
```

Icons with a filled variant expose both forms as constants and methods:

```rust
icons::STAR          // outlined
icons::STAR_FILL     // filled
icons::STAR.filled() // filled, useful for dynamic icon values
icons::STAR_FILL.outlined()
```

Referencing either form embeds both glyphs in the subset font. The base
constant always defaults to outlined; the `_FILL` constant explicitly selects
the filled shape.

## Gallery

Run `cargo run --example gallery` to browse and search the full catalogue.

## License

This crate is MIT OR Apache-2.0. Material Symbols fonts are under
[Apache 2.0](https://github.com/google/material-design-icons/blob/master/LICENSE);
the icons are [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
