---
name: rust-engineering
description: >-
  Curated Rust rules for Tusky covering idiomatic ownership/borrowing, error handling,
  allocation avoidance, unsafe invariants, concurrency, performance, and workspace design.
  Use when writing, reviewing, or refactoring .rs files or Cargo.toml in Tusky.
---

# Rust Engineering (Curated for Tusky)

Selected MIT-licensed rules from `leonardomso/rust-skills` (`0e94a9e517cb2539bfd30694f5d785f610c27374`; see [LICENSE](./LICENSE)). Non-relevant rules (async/tokio/axum/web/proc-macros/extra-dep allocators) were intentionally excluded.

## Tusky Precedence
- Do **not** add `anyhow`, `thiserror`, `smallvec`, `arrayvec`, `compact_str`, `thin-vec`, `bumpalo`, `tokio`, or `rayon` unless explicitly justified and approved.
- Keep `edition = "2021"` and `rust-version = "1.90"` in `Cargo.toml` (do not assume Rust 2024 features unless migrated deliberately).
- Keep `panic = "unwind"` in `[profile.release]` (`crates/shell/src/main.rs` relies on `catch_unwind` + `guard`).

## Task → Rule Lookup (Load Progressively)

Open only the rule files under `references/rules/` that apply to your active change:

| Category | Rules |
| --- | --- |
| **Ownership & Borrowing** | `own-borrow-over-clone`, `own-slice-over-vec`, `own-cow-conditional`, `own-arc-shared`, `own-rc-single-thread`, `own-refcell-interior`, `own-mutex-interior`, `own-rwlock-readers`, `own-copy-small`, `own-clone-explicit`, `own-move-large`, `own-lifetime-elision` |
| **Error Handling** | `err-result-over-panic`, `err-no-unwrap-prod`, `err-expect-bugs-only`, `err-question-mark`, `err-from-impl`, `err-context-chain`, `err-custom-type`, `err-lowercase-msg`, `err-source-chain` |
| **Memory & Drop** | `mem-with-capacity`, `mem-box-large-variant`, `mem-boxed-slice`, `mem-clone-from`, `mem-reuse-collections`, `mem-avoid-format`, `mem-write-over-format`, `mem-zero-copy`, `mem-smaller-integers`, `mem-assert-type-size`, `mem-take-replace`, `mem-drop-order`, `mem-shrink-to-fit` |
| **Unsafe & FFI** | `unsafe-safety-comment`, `unsafe-minimize-scope`, `unsafe-maybeuninit`, `unsafe-send-sync-manual`, `unsafe-sound-abstractions`, `unsafe-extern-block` |
| **Concurrency** | `conc-atomic-ordering`, `conc-scoped-threads`, `conc-thread-local` |
| **Performance** | `perf-profile-first`, `perf-release-profile`, `perf-iter-lazy`, `perf-iter-over-index`, `perf-collect-once`, `perf-collect-into`, `perf-drain-reuse`, `perf-entry-api`, `perf-extend-batch`, `perf-io-buffering` |
| **Workspace** | `proj-workspace-deps`, `proj-pub-crate-internal`, `proj-pub-super-parent`, `proj-pub-use-reexport`, `proj-lib-main-split`, `proj-build-rs-minimal`, `proj-msrv-declare`, `proj-flat-small` |
| **Hygiene** | `anti-empty-catch`, `anti-over-abstraction`, `test-fixture-raii` |

## Verification
- Cite applied rule IDs (e.g., `own-slice-over-vec`, `unsafe-safety-comment`) in review notes.
- Run with `RUSTFLAGS=-Dwarnings`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked`, `cargo test --workspace --locked`.
