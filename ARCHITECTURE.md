# Architecture

**Last Updated:** 2026-12-18

This file is the technical specification: layers, stack, conventions, structure and import rules. For project intent and direction, see VECTOR.md. Read VECTOR.md first, then this file, before writing code. `/invest-architecture` audits the codebase against what is declared here.

## Stack

Rust (edition 2024). Rationale: ADR-001; HTTP and URLs: ADR-003; images: ADR-004; front matter: ADR-006; the source view: ADR-011.

| Concern | Crate |
|---|---|
| UI shell; the document is our own widget | iced 0.14 |
| Text shaping and line breaking | cosmic-text, through iced's shared font system so that measuring and painting agree |
| Markdown | pulldown-cmark, with tables, strikethrough, task lists and YAML metadata |
| Frontmatter | yaml-rust2 |
| History, Bookmarks and settings files | serde, serde_json |
| Per-user data directory | dirs |
| HTTP(S) fetching | ureq 3, with rustls and webpki roots; no cookies, redirects off. rustls is also a direct dependency (no features of its own), only to recognise a certificate failure inside ureq's errors |
| URLs and relative-reference resolution | url |
| Handing links to the system | open, behind `services::opener` |
| Non-blocking file opens (unix only) | libc, in `services::files` |
| Image decoding | image 0.25, with only the png, jpeg, gif and webp codecs; drawn through iced's `image-without-codecs` |
| Unit tests | `cargo test` (built-in), insta for golden layout snapshots |
| Acceptance | Gherkin in `features/`, run by the `cucumber` crate (`tests/acceptance/`), with tempfile and futures; flate2 builds compressed test responses |
| Lint | rustfmt (`rustfmt.toml`) and clippy with `-D warnings` |

Fonts are bundled: `assets/fonts/` holds static Literata, Source Serif 4, iA Writer Quattro, Inter and JetBrains Mono, and Font Awesome Free's Solid and Regular icon fonts, unmodified (ADR-016), each with its OFL licence, embedded at build time. `theme::fonts::install()` evicts host faces with the same family names and corrects variant metadata that upstream files get wrong.

## Rendering pipeline

`fetch → parse → lay out → paint`. Each arrow is a pure function except fetch, which reads a local file (`services::files`) or fetches a page over HTTP (`services::web`); `session::web` decides what to send and what each response means.

```
bytes ──model::parse──▶ Document (tree) ──layout::layout(theme, width)──▶ Page ──ui paint──▶ pixels
```

`Page` is flat: shaped text buffers, fills, fragments (for hit-testing and selection), and heading anchors. The document widget culls each list to the viewport. The phase 1 plan proposed grouping these per block. A flat page was simpler and fast enough, so per-block grouping waits until incremental layout needs it.

## Layers

| Layer | Location | Rule |
|-------|----------|------|
| **Model** | `src/model/` | Markdown source → owned document tree, and the shared front matter (ADR-006) read into `FrontMatter`; `macros` replaces `{{page.name}}` in the text with those values. `frame` turns that front matter into the blocks around the body (byline, description, enclosure line, previous/next row), and `date` says RFC 822 dates in words. Pure. Depends only on pulldown-cmark and yaml-rust2 (frontmatter). |
| **Layout** | `src/layout/` | Tree + theme + width + known image sizes → `Page`; image boxes (scaled down by the pure `fit` to the column and `image_max_height`, ADR-012) and their placeholders, hit-testing, keyboard stops (`stops`: links and image notes in reading order, and `reach`, the rule for Tab), carets, selection and copy text, and `anchor` (keeping the reading position across relayouts). Pure apart from reading the shared font database. |
| **Session** | `src/session/` | Address parsing (files and `http(s)` URLs, and the built-in `Welcome` and `About` locations: `Welcome` has a blank address and `About` has `about:mdbrowser` (ADR-013); neither makes a History entry, and both share a link policy of web, mail and `about:mdbrowser` (with an optional `#section`); `Welcome` may show web images by absolute address, `About` shows none; `about` fills the About template with this build's version, licence, platform and optional commit, which are compile-time constants), link classification (every web link navigates; only mail leaves, and it waits in `State.leaving` until the reader sends `ConfirmLeaving` or `StayHere`), web fetch policy (`Accept`, status, redirects, which responses are readable Markdown, and refusing a public page's way into the local network), images (where each comes from, which load and when, the image limits, and the decoded-image cache), the source view (`View`: the page, or a one-block document of the fetched text; ADR-011), back/forward, previous/next post (`Neighbour`, from the document's `urlPrev` and `urlNext`), History, Bookmarks (`bookmarks`: one per address in the reader's own order; only a shown page History records can be bookmarked), and the reducer `step(state, event) → (state, effects)`. Pure. Effects are data. |
| **Theme** | `src/theme/` | The reader stylesheet: tokens (colour, type scale, spacing, and the fixed chrome text sizes in `chrome_text`) for the light, dark and custom palettes, the maximum image height, a length derived from the text size (`image_max_height`, ADR-012), the reader's `Look` (font, palette, text size and spacing) that `reading(look)` turns into a `Theme`, the `Appearance` choice (System resolves to a palette given the OS mode; seven presets are fixed `Colours` sets; Custom carries the reader's `Colours`), `colours` (hex parsing, the AA check and deriving the other tokens from page, text and link), bundled fonts, and `icons` (each chrome icon's Font Awesome glyph and weight, ADR-016). Data only, with one exception: `fonts::install()` loads the bundled faces into iced's process-wide font system once at startup. |
| **Content** | `src/content.rs` | All user-facing strings. |
| **Services** | `src/services/` | All I/O. `files` reads regular files under 16 MiB, and reads the launch arguments (`--version`, and an address or a path, which is turned into a `file://` address so characters like `#` stay in the name). `icon` decodes the window icon from `assets/icon/`. `images` reads or fetches an image and decodes it, one decode at a time, within ADR-004's limits. `web` fetches a page or an image through ureq: one fresh request per redirect hop carrying `Accept` and a fixed `User-Agent`, fixed limits, and no cookies. `opener` hands only http, https and mailto to the system, without a shell. `store` saves History, Bookmarks and settings in ticket order. `runner` serves the welcome and About pages bundled in the binary (`assets/welcome.md`, `assets/about.md`) and turns effects into iced tasks that report back as events. `background` runs blocking work and timers on their own threads. The only layer that touches `std::fs`, `std::net` (only through ureq, in `web`), `std::process` or `std::thread`. |
| **UI** | `src/ui/` | The iced application: dispatches events to the reducer, runs effects through `services::runner`, and draws state. Holds the document widget (paints a `Page`, turns input into messages), the Bookmarks, History and Settings panels, the chrome theme (`ui::chrome`, iced's theme built from the palette tokens), the OS light/dark mode, the page cache, the viewport (scroll position of the page and of its source, held anchor, applied image generation), the keyboard shortcut table and scroll keys (`keys`), `focus` (wraps buttons and choices so Tab reaches them and shows the ring, and reports the focused stop's name for the status line: an icon button's name, or a link's address from the document widget), `icon` (icon buttons: glyph, tooltip and name) and `panels` (which side panels are open for a window width: Bookmarks and History share a side, Settings has the other). Chrome geometry (panel width, `MIN_WINDOW`, the focus ring's size) is in `ui`; only text sizes and colours are theme tokens. Owns no browsing logic. |

Every module belongs to exactly one layer. If you're unsure where something goes, and it can be pure, put it in `model`, `layout` or `session`.

## Import Direction

- `ui` may use every other layer.
- `services` may use `model`, `session` and `theme` value types (`ReadingFont`, `Appearance`, `Colours`, `TextSize`, `Spacing`) and the `theme::colours` functions for hex and the AA check, never `ui`.
- `content` may use `session` and `theme` enums, to key its strings. Only `ui` uses `content`.
- `layout` may use `model` and `theme`.
- `model` and `theme` use nothing else from this crate. `session` uses `model` (to parse loaded documents) and the `theme` settings types (`ReadingFont`, `Appearance`, `Colours`, `Which`, `TextSize`, `Spacing`, `Palette`) with the `theme::colours` hex parser and AA check (`Unreadable` is its refusal), the `url` crate for addresses, and `iced::advanced::image::Handle` (also exported as `iced::widget::image::Handle`) as a value type for decoded images.
- Pure layers (`model`, `layout`, `session`, `theme`) never perform I/O and never use iced's runtime (`Task`, `Element`). Iced *value* types (`Color`, `Font`, `Rectangle`, image `Handle`) are allowed.

## How to Add a Feature

1. **Acceptance scenario** in `features/` describing the behaviour.
2. **Pure logic first**, in `model`, `layout` or `session`, test first.
3. **Content and theme** additions as needed.
4. **Service**, if it needs I/O.
5. **UI last**: wire messages and paint.

## Conventions

- Rust defaults: `snake_case` modules and functions, `CamelCase` types, formatted by rustfmt.
- Functional style: functions take values and return new values. Mutation stays local to a function (builders, accumulators) and never leaks through shared state. No trait-object hierarchies without an ADR.
- No `unsafe`.
- Tests live beside the code in `#[cfg(test)] mod tests`. Layout gets golden snapshots for the corpus documents whose glyphs are all in the bundled fonts. Documents that fall back to host fonts (mixed scripts, symbols) get smoke tests only, because fallback faces differ between machines.
- Non-test code stays under roughly 300 lines per file: count up to the `#[cfg(test)]` module, and test files (`tests/`, `*_tests.rs`, `tests.rs`, golden snapshots) are exempt. Split by responsibility before that.

## What Not to Do

- **Never produce or interpret HTML.** Raw HTML in a document is stripped: tags, comments and declarations are removed, and the text between them is kept (ADR-002). Code spans and code blocks are never stripped.
- No I/O outside `services`.
- No hardcoded colours, sizes or fonts outside `theme`.
- No inline user-facing strings outside `content`.
- No business logic in `ui`.
- No dependency on host font metadata for the reading face. Bundle the fonts.
- No implementation before tests.

## Project Structure

- `src/` — the crate, one directory per layer; `lib.rs` exposes the layers, `main.rs` only starts `ui::app`
- `assets/fonts/` — bundled typefaces and their licences
- `assets/welcome.md` — the built-in welcome page, a document served by `services::runner`
- `packaging/` — the Windows NSIS template and the Linux desktop template that register "Open with" for Markdown without taking the default (ADR-009; `tests/packaging.rs` guards them). The packager config is in `Cargo.toml` `[package.metadata.packager]`
- `assets/icon/` — the app icon: `icon.svg` and the simplified `icon-small.svg`, with PNGs, `icon.ico` and `icon.icns` made by `scripts/icons.sh` and committed. `about.toml`, `about.hbs` and `scripts/notices.sh` make `THIRD-PARTY-NOTICES.html` (git-ignored; each release ships it), and CI fails on a dependency licence off the allow-list
- `assets/about.md` — the About page template (ADR-013): `{version}`, `{build}` and `{licence}` are filled by `session::about`. Its prose (what the app sends and stores, the FAQ) is checked by hand at each release
- `features/` — Gherkin acceptance scenarios
- `docs/` — reader-facing documents that aren't doctrine; today `bonbon-charter.md`, the clause-by-clause comparison with bonBon's charter (a change that moves a clause updates it in the same PR)
- `tests/` — `acceptance/` (the cucumber runner, steps and a local test web server) and `support/` (the shared HTTP test helper)
- `DESIGN.md` — documents the reader stylesheet in `src/theme/`; the code wins when they disagree
- `corpus/` — sample Markdown documents for golden tests and manual checks
- `scripts/shoot.sh` — screenshots documents in each font and appearance, and at chosen text sizes (`-s`), spacings (`-p`) and custom colours (`-c page,text,link`) (Hyprland + grim); with no document it shoots the welcome page. It uses a scratch store via `MDBROWSER_DATA_DIR`, which redirects History, Bookmarks and settings away from the real data directory.
- `vector/` — Investiture doctrine tree: `decisions/`, `plans/`, `research/`, `schemas/`, `audits/` (the latest `invest-doctrine` and `invest-architecture` reports)
- `.github/workflows/` — CI: fmt once, then clippy → test on Linux x64, Linux ARM64, macOS (Apple Silicon; `release.yml` packages on Intel) and Windows, plus a release build on `main` (not on pull requests) and a weekly run that keeps the build cache warm; the toolchain is pinned in `rust-toolchain.toml`; a final `ci` job is the single required check. `release.yml` runs on a `v*` tag, packages with cargo-packager, smoke-tests each package and opens a draft GitHub Release (ADR-009)
