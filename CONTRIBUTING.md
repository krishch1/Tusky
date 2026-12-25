# Contributing to Tusky

Start with [docs/DESIGN.md](docs/DESIGN.md) for the core architecture and rules.

## Building

[Rust](https://rustup.rs) (1.90+) and the Visual Studio C++ build tools are required on Windows 11 x64.

```powershell
cargo build -p smooth-shell --profile fast   # fast local build
target\fast\tusky.exe --try                  # run beside your taskbar, no keys taken
```

Use `--try` during development. If you hide the Windows taskbar and anything goes wrong, run `tusky --restore`.

## Before Sending a Change

```powershell
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

- Put OS-independent logic in `crates/core` with unit tests.
- Check UI changes with rendered screenshots in dark, light, and Polish (`pl`) modes:
  `target\fast\tusky.exe --render settings-bar out.png`
- Keep idle CPU near zero: nothing should poll continuously when nothing is happening.
- Anything touching taskbar hiding/restoring must survive `taskkill /F`.
- Keep `unsafe` confined to `crates/platform`, `crates/compose`, and window-layer files in `crates/shell`.
- Route user-facing text through `tr("…")` and add Polish translations in `crates/core/src/pl.txt`.
- Avoid adding new dependencies without a clear need.

## Making a Release

1. Add a `## x.y.z` section at the top of [CHANGELOG.md](CHANGELOG.md). Use plain headings, lists, and sentences.
2. Update `version = "x.y.z"` in [Cargo.toml](Cargo.toml) and run `cargo check` so `Cargo.lock` matches.
3. Verify the local build and tests pass.
4. Commit, tag, and push:
   ```powershell
   git tag vx.y.z
   git push origin main vx.y.z
   ```

The [release workflow](.github/workflows/release.yml) verifies that the tag, `Cargo.toml`, and `CHANGELOG.md` agree, runs the full test suite, builds `target/release/tusky.exe`, generates `tusky.exe.sha256`, and publishes the GitHub Release.

## Reporting Issues

Include your Windows build (`winver`), monitor count and scaling, whether it reproduces with `--try`, and `%LOCALAPPDATA%\Tusky\crash.txt` if present.

## Licence

`motion`, `shapes`, and `compose` are licensed under MIT or Apache-2.0. Everything else is GPL-3.0-only, matching upstream [Smooth](https://github.com/fursonek/smooth).
