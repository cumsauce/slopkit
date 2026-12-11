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

## Web

`web/` is slopkit in HTML, published to GitHub Pages on every push to main:

- **`web/kit/`**: the element kinds drawn in HTML, with the same names and props, so design
  mocks (in each app's own repo) are built from the pieces slopkit draws. Mocks load it from
  `../slopkit/web/kit/` and the tokens from `../slopkit/web/tokens.css`.
- **Gallery** (`index.html`): `gallery()`, drawn by the kit, plus kinds proposed for slopkit
  that only the kit has so far.
- **Reference** (`reference.html`): each kind's properties from its schema, the tokens and the
  icon names.
- **API**: `cargo doc`.

After changing kinds, tokens or icons:

```bash
cargo run --example web_data     # gallery.json, kinds.json, icons.json
python3 web/luau_types.py        # luau/ui.luau, typed from kinds.json
python3 web/sync_tokens.py       # tokens.css, tokens.json
python3 web/check.py             # the kit draws every kind and only slopkit's icons
```

To see the kinds as Bevy draws them, `cargo run --example gallery --features window`
(add `-- --shot out.png` to save a screenshot and quit).

CI fails when these are stale. To look at the pages locally, serve the repo root (the fonts are
in `assets/`), e.g. `python3 -m http.server` and open `/web/`.

## Luau

`luau/ui.luau` is the `ui` module (`--!strict`, typed from the kinds' schemas). With the `lua`
feature, `element::lua::module` loads it; a host can instead copy it next to its scripts and
`require` it, so a misspelt kind or property, a wrong type or a bad `variant` is an error in
`luau-analyze` before anything runs:

```lua
local ui = require("./ui")
return ui.popover{ title = "Town",
  ui.number{ label = "Spacing (m)", bind = "town.spacing", value = 24 },
  ui.button{ label = "Run", action = "run:town", variant = "primary" } }
```

Named fields are properties and the list part is children (`nil`, `false` skipped, lists spread).
Which properties each kind takes is in the reference page. The file is generated: change a kind in
Rust, then run `cargo run --example web_data && python3 web/luau_types.py`; CI fails when it is stale.
