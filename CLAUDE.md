# mdbrowser-native

A browser for the web of Markdown, written in Rust with iced. It parses `.md` into a tree and draws it with its own layout engine, with no HTML, DOM or webview.

## Doctrine: read in this order
1. **VECTOR.md** — why this project exists, who it serves, and its direction. (Owned by Investiture.)
2. **ARCHITECTURE.md** — layers, stack, conventions and import rules. This is the structural authority. (Owned by Investiture.)
3. This file — operational rules.

The stack ownership model and cadence rule live in `~/.claude/CLAUDE.md` (§ Stack composition): the doctrine here belongs to Investiture, while execution and per-PR review belong to agentic-dev-team. Run `/invest-architecture` for periodic audits. `arch-review` checks boundaries per PR. ADRs go through `invest-adr` into `vector/decisions/`.

## Essential Commands

Run them in this order before calling a change done (test → build → lint):

```
cargo test
cargo build
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

CI (`.github/workflows/ci.yml`) runs the same gates (the build in release mode, and on `main` only), plus a licence gate: `scripts/notices.sh` (needs `cargo install --locked cargo-about --features cli`) fails if a dependency has no licence on `about.toml`'s allow-list, and writes `THIRD-PARTY-NOTICES.html`, which every release bundle must ship (ADR-013). Run it when you add a dependency. Keep the two in sync. CI uses the toolchain pinned in `rust-toolchain.toml`; bump the pin by hand when a new stable is wanted.

`cargo run --release -- <path.md>` runs the app. `scripts/shoot.sh -f "literata inter" corpus/index.md` screenshots documents in each font, using a scratch store. Read the screenshots to check rendering.

## Language notes

The global JS style defaults (quotes, semicolons, pnpm) don't apply here. rustfmt and clippy are the style authority. The functional-style preference still applies; see ARCHITECTURE.md § Conventions.

## Prior art

- `~/projects/mdbrowser`: the predecessor (Tauri + Svelte + webview). Its acceptance behaviour is carried over in `features/`.
- `~/projects/mdbrowser-spike`: the throwaway spike that validated this stack. Findings are in `vector/research/2026-10-28-spike-findings.md`. Its tested `src/{model,session,links,layout}.rs` are reference material: port them deliberately, test first, rather than copying them wholesale.
- [scripting/markdownWeb](https://github.com/scripting/markdownWeb): the Web of Markdown proposal, a community front matter vocabulary and an example corpus (the scripting.com archive in Markdown). This is the interop target; see `vector/research/interviews/INT-001.json`.
- [bonBon's charter](https://github.com/scripting/bonBon/blob/main/docs/charter.md): Dave Winer's statement of what a Markdown browser is. `docs/bonbon-charter.md` compares it with mdBrowser clause by clause. A change that moves a clause's status updates that page in the same PR.
