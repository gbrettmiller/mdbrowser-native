## Doctrine Audit

**Files audited:** VECTOR.md, CLAUDE.md, ARCHITECTURE.md (cross-checked against `src/`, `tests/`, `docs/`, `Cargo.toml`, `vector/decisions/`)
**Project stage:** development
**Run:** 2026-12-18, on `main` at e312986 (after PRs #53, #54, #55). CI on `main` is green.

### Findings

#### STRUCTURE — medium
- `docs/` (holds `bonbon-charter.md`) exists on disk, and CLAUDE.md and VECTOR.md link to it, but the `ARCHITECTURE.md` Project Structure tree doesn't declare it.

#### DRIFT — medium
- `ARCHITECTURE.md:Conventions` says non-test code stays under about 300 lines. Three files are over: `ui/document.rs` (462 before its test module), `ui/focus.rs` (427) and `ui/app.rs` (419). Carried over from the 2026-10-31 audit and grown since.

#### GAP — low
- `VECTOR.md:Open Questions` ("Accept `text/x-opml`…") points at "phase 9" for `/.well-known/toc.opml`. Direction has no phase 9 for it (item 9 is Bookmarks; OPML sits under item 11, Discovery), and the charter page (#10, "Not yet") is the real home.
- `VECTOR.md:Direction 11` (Discovery) doesn't say that `toc.opml`, `bonbon.json` and reader scripting were weighed and left out. `docs/bonbon-charter.md` has it; one line here would keep the two in step.
- `ARCHITECTURE.md:Stack` doesn't list ADR-014 and ADR-015 (both *proposed*) and VECTOR.md doesn't mention them. Fine while they're proposals; note it before either is accepted.
- `ARCHITECTURE.md:Layers` (Services) says `services` is the only layer touching `std::net`, but `session/network.rs` imports address types as values. The rule should say "performing network I/O". Carried over.
- `Cargo.toml` names the package `mdbrowser`; the repo, VECTOR.md and CLAUDE.md say `mdbrowser-native`. A naming choice, carried over.
- `ARCHITECTURE.md` `Last Updated` reads 2026-11-03; later changes (ADR-016 icons, ADR-017, macros) landed after it.
- `VECTOR.md:Research Status` stops at Phase 5; phases 6 onward (source view, bookmarks, icons, About) have plans or ADRs but no rows.

#### PLACEHOLDER — info
- None. All three files are filled in. `vector/research/assumptions/` ASM-001 to ASM-006 are still drafts, as VECTOR.md says.

### Checked and sound
- Every layer directory declared in `ARCHITECTURE.md` exists; every `src/` directory is declared.
- Stack matches `Cargo.toml` (iced 0.14, pulldown-cmark, yaml-rust2, ureq 3, rustls, url, open, image, serde, dirs; `libc` is unix-only; dev: cucumber, insta, tempfile, futures, flate2).
- No contradiction between CLAUDE.md and ARCHITECTURE.md; VECTOR.md constraints (no HTML, bundled fonts, no cookies) match the stack and the import rules.
- The 2026-10-31 contradictions (web links, README, ADR-005 banner) are resolved; the stale Ship Criteria boxes were updated.
- New this cycle and consistent: ADR-017 and the "Not a tabbed browser" line; `macros` in the Model row; `{{page.name}}` in Direction 3.

### Summary
- Critical: 0 | High: 0 | Medium: 2 | Low: 7 | Info: 0
- Doctrine health: SOUND (minor gaps)

### Recommended Actions
1. `ARCHITECTURE.md:Project Structure` — add `docs/` (the charter comparison page) and bump `Last Updated`.
2. `VECTOR.md:Open Questions` — change "phase 9" to a pointer at `docs/bonbon-charter.md` row "Table of contents"; add a line to Direction 11 that `toc.opml`, `bonbon.json` and scripting are charter gaps tracked there.
3. Decide on the three files over 300 lines: split `ui/document.rs`, `ui/focus.rs` and `ui/app.rs`, or loosen the rule for `ui`.
