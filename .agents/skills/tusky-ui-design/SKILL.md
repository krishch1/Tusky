---
name: tusky-ui-design
description: >-
  Native desktop UI design skill for Tusky and Tusky Studio. Covers visual hierarchy, typography,
  spacing/alignment tokens, native glass materials, light/dark parity, perceptual consistency,
  keyboard navigation, accessibility, responsive layout/overflow, native settings UX, and headless
  screenshot verification. Use when editing crates/shell/src/views/*, crates/shell/src/ui.rs,
  crates/shell/src/layout.rs, or crates/core/src/{layout,presets}.rs. Never generate React/CSS/web UI.
---

# Tusky UI Design

Design polished, restrained, high-craft **native** desktop UI painted via `crates/compose` (Direct2D/DirectWrite + `Windows.UI.Composition`). Load [visual-tokens-and-preview.md](./references/visual-tokens-and-preview.md) for current token values, view modules, and `--render` commands.

## Strict Stack Boundary
- **Native only:** Never generate React, HTML/CSS, Tailwind, WebView2, or Vercel component code for Tusky's UI. (Only use web skills if the user explicitly asks to build an external website.)
- **No extra UI dependencies:** Reuse `crates/shell/src/ui.rs` controls (`row`, `pick`, `toggle`, `switch`, `slider`, `button`, `button_kind`, `field`, `section`, `note`).

## Design Principles
1. **Hierarchy & calm density:** One clear focal element per view; generous vertical rhythm; avoid stacked boxes inside boxes or noisy decorative chrome/emoji labels.
2. **Typography & localization:** DirectWrite system font (`Segoe UI`, user-overridable via `look.font`) with tabular/sized numbers (`Flow::sized`) so clocks, percentages, and speeds never jitter. Route **every** visible label through `tr("…")` and add Polish translations in `crates/core/src/pl.txt` (Polish runs 20–40% longer—design rows to avoid truncation!).
3. **Consistent spatial tokens:** Derive bar heights, slots, gaps, edge margins, reveal reach, and reserved strips from `BarMetrics` (`crates/core/src/layout.rs`) so drawing, hit-testing, tooltips, auto-hide, and AppBar strips always stay synced.
4. **Native glass & restraint:** Keep island borders crisp (`1 px` hairline rim), shadows compact on bar islands (`GlassStyle::bar`), and magnified icons contained inside island borders. Balance tint (`0.30–0.95`) so light glass never looks muddy over dark wallpapers and dark glass keeps readable contrast.
5. **Responsive & overflow-safe:** Handle narrow widths (`620–800 px`), ultrawides, tall portraits, and `1.0x–2.0x` DPI scaling plus `Size::{Small, Normal, Large, Larger}`. Never clip or overlap islands across `Left` / `Center` / `Right` zones.
6. **Keyboard & screen-reader access:** Every interactive control registers a `Spot` with accurate `Role`, label, detail/value, focus ring, and logical reading order (`Page::order()`).
7. **Original presets (Tusky Studio):** Differentiate presets via genuine geometry, radius, material, lighting, zone rhythm, and motion character—not shallow recolors or borrowed third-party theme names. Keep `Tusky Default` matching `Config::default()`.

## Official References
- Windows 11 design principles (Fluent): https://learn.microsoft.com/en-us/windows/apps/design/
- DirectWrite typography: https://learn.microsoft.com/en-us/windows/win32/directwrite/direct-write-portal
- WCAG contrast reference: https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html

## Verification
1. Render affected views via `target\fast\tusky.exe --render <view> <out.png>` in **dark**, **light**, and **Polish (`pl`)** (e.g., `settings-bar`, `bar`, `home`, `quick`, `start`). Note: `--render` uses the software path, so verify compositor glass/shadow/magnification **live** too.
2. Inspect every rendered PNG visually for truncation, alignment, contrast, spacing, and clipped corners.
3. Run `cargo test --workspace --locked` (`everything_has_a_translation`, `layout::tests`, `presets::tests`, `views::bar::tests`).
