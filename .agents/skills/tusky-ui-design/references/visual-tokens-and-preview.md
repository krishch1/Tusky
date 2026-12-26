# Tusky Visual Tokens & Headless Preview

## Current Spatial & Shape Tokens
- `crates/core/src/layout.rs`:
  - Defaults: `DEFAULT_ICON_SIZE = 26.0`, `DEFAULT_ISLAND_GAP = 8.0`, `DEFAULT_EDGE_MARGIN = 8.0`
  - Ranges: `ICON_SIZE_RANGE = (18.0, 38.0)`, `ISLAND_GAP_RANGE = (0.0, 24.0)`, `EDGE_MARGIN_RANGE = (0.0, 24.0)`
  - Heights: `BASE_BAR_H = 40.0`, `PILL_EXTRA_H = 6.0`, `ICON_SLOT_PAD = 16.0`, `ICON_BAR_PAD = 14.0`, `STRIP_PAD = 4.0`
  - Hide/reveal: `MIN_REVEAL_REACH = 80.0`, `REVEAL_PAD = 26.0`, `MIN_HIDE_TRAVEL = 76.0`, `HIDE_PAD = 22.0`
- `crates/shell/src/views/mod.rs` (`radius`):
  - `What::Island(_) => (h / 2.0).min(24.0)`
  - `What::Menu(_) => 18.0`, `What::Carried(_) => 15.0`, `What::Tip(_) => 11.0`, `What::Widget(_) | What::Weather | What::Windows(_) => 24.0`, others `=> 28.0`
- `crates/compose/src/glass.rs`:
  - Bar island shadow: `BAR_SHADOW_REACH = 14.0`, `BAR_SHADOW_CORNER = 18.0`, `BAR_SHADOW_SCALE = 0.65`
  - Floating panel shadow: `PANEL_SHADOW_REACH = 34.0`, `PANEL_SHADOW_CORNER = 22.0`
- `crates/shell/src/surface.rs`:
  - Dock icon magnification: `GROWTH = 1.18` (stays inside island border across `18–38 px` icons)

## View Modules (`crates/shell/src/views/`)
`bar.rs`, `clips.rs`, `home.rs`, `menu.rs`, `mod.rs` (topics/keys/sizes/radii), `quick.rs`, `settings.rs`, `start.rs`, `switcher.rs`, `update.rs`, `welcome.rs`, `widgets.rs`.

## Headless Rendering (`crates/shell/src/render.rs`)
Run with `Start-Process -Wait -NoNewWindow` in PowerShell so the GUI-subsystem binary completes before reading the output file:
```powershell
$exe = 'target\fast\tusky.exe'
Start-Process -FilePath $exe -ArgumentList @('--render', 'settings-bar', 'out-dark.png') -Wait -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @('--render', 'settings-bar', 'out-light.png', 'light') -Wait -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @('--render', 'settings-bar', 'out-pl.png', 'pl') -Wait -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @('--render', 'bar', 'bar-dark.png') -Wait -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @('--render', 'home', 'home-dark.png') -Wait -NoNewWindow
```
Optional flags supported by `render.rs`: `light`, `pl`, `scale=1.5`, `wall=<path>`, `accent=#rrggbb`.
Common shot names: `bar`, `home`, `month`, `notes`, `start`, `search`, `code`, `clips`, `shot`, `quick`, `wifi`, `bluetooth`, `sound`, `power`, `weather`, `switcher`, `welcome0..2`, `settings-<page>`, `widget-<island>`, `pill-<mode>`.

Save scratch renders outside the repo (never leave throwaway PNGs in git).
