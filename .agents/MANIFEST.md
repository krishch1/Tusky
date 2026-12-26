# Tusky Project-Local Agent Skills Manifest

Installed on: `2026-12-26`  
Antigravity version observed: `2.43.1` (`%LOCALAPPDATA%\Programs\Antigravity\Antigravity.exe`)  
Workspace root: `<repo-root>`  
No pre-existing `AGENTS.md`, `GEMINI.md`, or `.agents/` files existed in the workspace, and no global configuration files were modified (therefore no backups of overwritten files were required).

## Upstream Sources & Pinned Revisions

| Repository | Pinned Commit SHA | License | Status | Selected Into |
| --- | --- | --- | --- | --- |
| `https://github.com/leonardomso/rust-skills` | `0e94a9e517cb2539bfd30694f5d785f610c27374` (`2026-11-26`) | MIT | Installed (curated subset, 64 rules + `LICENSE`, custom Tusky index `SKILL.md`) | `.agents/skills/rust-engineering/` |
| `https://github.com/adxptived/Rust-Skills` | `bd613eb85d52620b70a2d1b8d69820b79eee9992` (`2026-05-27`) | MIT | Installed (2 skills + `LICENSE` only) | `.agents/skills/rust-performance/`, `.agents/skills/rust-memory-optimization/` |
| `https://github.com/ytakano/rust_skills` | `9692ab77d916cb5aeb7f190651b76861c8a876f0` (`2026-07-23`) | **None / Unlicensed** | **Not vendored** (no `LICENSE` file or license grant found in repo) | Hardening, FFI, `unsafe`, bounded-execution, and RAII invariants authored originally inside `tusky-native-windows`, `tusky-motion-engine`, and `tusky-performance` |

Excluded from `leonardomso/rust-skills`: `checks/` (`*.py`, `check.sh`), async/tokio/web/proc-macro/serde/doc/naming bloat, and allocator/error rules requiring unapproved external crates (`anyhow`, `thiserror`, `smallvec`, `arrayvec`, `compact_str`, `thin-vec`, `bumpalo`, `rayon`).

Excluded from `adxptived/Rust-Skills`: all other 21 skill directories (`rust-axum`, `rust-dioxus`, `rust-ml`, `rust-wasm`, etc.).

## Installed Project-Local Skills (`.agents/skills/`)

| Skill | Origin | Files | Notes |
| --- | --- | --- | --- |
| `rust-engineering` | `leonardomso/rust-skills` (MIT) + curated index | 66 | `LICENSE`, `SKILL.md`, 64 selected `.md` rules |
| `rust-performance` | `adxptived/Rust-Skills` (MIT) | 6 | `LICENSE`, `SKILL.md`, 4 reference `.md` files |
| `rust-memory-optimization` | `adxptived/Rust-Skills` (MIT) | 4 | `LICENSE`, `SKILL.md`, 2 reference `.md` files |
| `tusky-native-windows` | Custom (original) | 2 | `SKILL.md`, `references/tusky-platform-map.md` |
| `tusky-motion-engine` | Custom (original) | 2 | `SKILL.md`, `references/spring-math-and-compositor.md` |
| `tusky-ui-design` | Custom (original) | 2 | `SKILL.md`, `references/visual-tokens-and-preview.md` |
| `tusky-performance` | Custom (original) | 2 | `SKILL.md`, `references/etw-and-memory-gate.md` |
| `tusky-color-science` | Custom (original) | 2 | `SKILL.md`, `references/oklch-and-contrast-math.md` |

## Routing & Rule File
- `AGENTS.md` (4,231 bytes; Antigravity per-file cap is 24,000 bytes).

## Security Notes
- Zero executable scripts (`.sh`, `.ps1`, `.bat`, `.cmd`, `.py`, `.js`, `.ts`, `.exe`, `.dll`, `.msi`) were copied into `.agents/skills/`.
- Zero MCP servers, background services, or Rust runtime dependencies were added.
- Skills are development-time guidance only and are not bundled into `tusky.exe`.

## Rollback Instructions
To remove all project-local Antigravity configuration added by this task without touching Tusky source code:

```powershell
Remove-Item -LiteralPath '<repo-root>\.agents' -Recurse -Force
Remove-Item -LiteralPath '<repo-root>\AGENTS.md' -Force
```

Verify afterwards with `git -C '<repo-root>' status --short`.
