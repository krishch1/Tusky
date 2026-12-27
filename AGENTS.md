# Tusky — Workspace Rules & Skill Routing

Tusky is a lightweight native Windows 11 shell and bar written in Rust (6-crate workspace: `crates/core`, `crates/motion`, `crates/shapes`, `crates/compose`, `crates/platform`, `crates/shell`). Internal crate names remain `smooth-*` and `Cargo.toml` pins `windows = "=0.62.2"`, `edition = "2021"`, `rust-version = "1.90"`, and `panic = "unwind"` (required by `catch_unwind` + `guard`).

## Hard Constraints
- **Idle Working Set ceiling:** **≤ 100 MB** steady-state idle (preferred **75–85 MB**; main + guard tracked separately and combined). Never fake numbers by trimming the main process working set.
- **Native-only stack:** `Windows.UI.Composition`, Direct2D/DirectWrite, Direct3D 11 (WARP-first in `crates/compose/src/gfx.rs`), Win32/WinRT. **No** Electron, WebView2, Chromium, Skia, third-party widget ecosystems, Pulse, or extra background services.
- **Minimal dependencies:** Do not add crates (e.g., `tokio`, `anyhow`, `thiserror`, `smallvec`, `bumpalo`, `compact_str`) without demonstrated need and approval. Note: this overrides generic crate suggestions inside vendored Rust skills.
- **Safety & recovery:** Keep `unsafe` in `crates/platform`, `crates/compose`, and window-layer files of `crates/shell`. Taskbar hiding must preserve `taskbar.txt` and survive `taskkill /F` via `guard.rs`. Keep `replace_taskbar`, `win_key`, `alt_tab`, `media_keys`, `clips_key`, and `updates` defaulting to `false`.
- **Localization & verification:** Route visible text through `tr("…")` with Polish entries in `crates/core/src/pl.txt`. Verify changes with `RUSTFLAGS=-Dwarnings`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked`, `cargo test --workspace --locked`. Do not commit, push, or release without explicit request.
- **Do not overwrite global rules:** Global safety, precision, and precedence rules remain authoritative.

## Selective Skill Routing (Load 1 Primary Skill First)
Read `SKILL.md` only when matched; load `references/` progressively. Do **not** preload all skills or run duplicate planners.

| Task Area | Primary Skill | Supporting Skills (Only When Needed) |
| --- | --- | --- |
| **Architecture & planning** | `graphify` (if graph exists) or `codebase-design` | `gravitas`, `ponytail`, `domain-modeling` (pick **one** workflow; never stack planners) |
| **Rust implementation** | `rust-engineering` | `ponytail`, `superpowers:test-driven-development` (do **not** duplicate with global `test-driven-development`) |
| **Windows APIs & rendering** | `tusky-native-windows` | `context7-cli` (`CTX7_TELEMETRY_DISABLED=1`, pinned `windows 0.62.2`); `differential-review` / `sharp-edges` for `unsafe`/FFI |
| **Tusky Motion 2.0** | `tusky-motion-engine` | `rust-engineering`, `context7-cli` (only if API uncertain) |
| **Tusky Studio (native UI)** | `tusky-ui-design` | `tusky-native-windows`; `--render` + live visual checks (**never** activate Vercel/React/CSS skills unless working on a separate website) |
| **Tusky Chameleon (color)** | `tusky-color-science` | `rust-memory-optimization` / `rust-performance` for extraction/cache paths |
| **Performance & RAM gate** | `tusky-performance` | `rust-performance` or `rust-memory-optimization` (Windows/ETW overrides Linux tool tips) |
| **Security & final review** | `security-audit` (guidance / diff review by default) or `differential-review` | `sharp-edges`, `superpowers:verification-before-completion` (focus on FFI, native handles, `unsafe`, updater SHA-256, TOML/profile parsing) |

## Token Discipline (Hydrogen Budget)
- Default to **1 primary domain skill** per task; add supporting skills only for concrete gaps.
- Use `graphify` or targeted `Select-String` / `rg` instead of scanning the full repo.
- Use `context7-cli` only when docs for a pinned API are genuinely uncertain.
- Use `caveman` for concise status updates and summaries; never compress away safety findings, `unsafe` invariants, exact errors, test failures, or rollback steps.
- Avoid redundant subagents and duplicate code-review passes; keep handoff notes short and factual.
- Project-local skills live in `.agents/skills/` and are development-time resources only (never runtime dependencies). See `.agents/MANIFEST.md` for pinned sources, licenses, and rollback steps.

## Security Audit Profile (Focused, Sequential, Low-Token)
- Skill: `.agents/skills/security-audit/` (Cloudflare `security-audit-skill`, MIT, pinned `ff8913ca900023b4b50b7d0db54fb9c321d7d29f`). Default to **guidance mode** or **diff review** (`--request change`); never start a full audit without explicit approval.
- Always pass `--exclude .agents` to `advise.cjs` / `unit-review/plan-units.cjs` so skill files are excluded from Tusky's unit count.
- **Sequential & scoped:** run **`--parallel 1`** at effort `medium` (unless `high` is explicitly requested). Audit high-risk boundaries one slice at a time instead of all 18 units at once:
  1. `crates/platform` (Win32/WinRT, taskbar worker, clipboard, hooks, SQLite)
  2. `crates/shell/src/update.rs`, `pick.rs`, `guard.rs`, `win.rs`, `install.rs` (updater SHA-256, picker IPC, guard, autostart)
  3. `crates/compose` (`unsafe` D3D11/D2D/Composition)
  4. `crates/core/src/config.rs`, `profiles.rs`, `store.rs` (TOML/profile parsing, atomic saves)
- Require explicit user approval before launching reviewer agents, sending public package names to OSV (`deps/scan-deps.cjs --yes`), or fetching dependency archives.
- Keep reports/baselines **outside** the repo (default `~/security-audit-skill/tusky/run-<N>`); never commit unfixed findings. On Windows without a container/VM, prefer read-only unit/diff review (no target code execution).
