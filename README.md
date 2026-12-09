# slopkit

Shared Bevy 0.20 UI components for Mapper, Modeler and anything else built on
the same look. It started as Modeler's `modeler_ui` crate.

- **Tokens**: colours (`BG`, `PANEL`, `RAISE`, `LINE`, `FG`, `DIM`, `ACCENT`,
  ...), the type scale (`Type`), spacing and radii.
- **Text and fonts**: `text`, `text_in`, `face`, `font_at` (IBM Plex, embedded).
- **Icons**: `Icon`, `icon` (Lucide line icons, tinted where used).
- **Pieces**: `Ui` kinds (tabs, rows, chips, buttons), `paint`, `section`,
  `badge`, `kbd`, `kv`, `divider`, `swatch`, `dot`.
- **Controls** on Bevy's headless widgets (`bevy_ui_widgets`):
  `text_field` + `TextFieldFrame` or `text_frame` (or the ready `text_box`), `button`,
  `icon_button` (`fixed_icon`), `slider`, `color_input` (`ColorInput`,
  sends `ValueChange<Color>`), `FocusRing`.

Nothing here depends on Feathers.

## Use

```toml
slopkit = { path = "../slopkit" }
```

```rust
app.add_plugins(slopkit::SlopkitPlugin);
```

## Add to it

A component goes here when two apps can use it. Keep it generic (no app
types), give it tests, and add it to the list above.

## Designs

slopkit holds no HTML prototypes. Each app keeps its own (Modeler's in
`modeler/design`, which generates its `tokens.css` from this crate's
`src/lib.rs`).
