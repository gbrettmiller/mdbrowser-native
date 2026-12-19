---
# VECTOR.md — Project Doctrine
# Single source of truth for project intent, audience, and knowledge.
# Read this before CLAUDE.md. Read CLAUDE.md before writing code.
vector_version: "0.1"
project:
  name: "mdbrowser-native"
  description: "A desktop browser for the Web of Markdown that parses .md into a document tree and draws it natively, with no HTML, DOM or webview anywhere."
  stage: "development"  # discovery | definition | development | delivery | maintenance
  started: "2026-10-28"
  repo: "https://github.com/gbrettmiller/mdbrowser-native"
owner:
  name: "gBRETT"
  role: "Developer and product owner"
knowledge:
  research: "./vector/research/"
  schemas: "./vector/schemas/"
  decisions: "./vector/decisions/"
---

# Identity

## Problem Statement
Markdown is now a common format on the web (READMEs, docs sites, `llms.txt`, notes, whole blog archives), but every way of reading it first converts it to HTML. That pulls in the whole web platform, including writer-controlled CSS and scripts, and lets HTML's presentation model decide how Markdown looks. The predecessor `mdbrowser` was, in effect, an HTML browser that only accepted Markdown.

The people who feel this most are the early **Web of Markdown** community (INT-001): writers who already publish Markdown from their own tools, and readers who want writing from many authors to look the way *they* like to read. For them, an HTML browser defeats the point. It hands appearance back to the writer, carries "all the dangerous stuff", and has no notion of the shared metadata (author, date, previous/next post) that the Markdown files carry.

## Target Audience
Readers who follow independent writers (blogs, newsletters and documentation) and want one comfortable, consistent presentation they control, with nothing running but the text. Writers who publish Markdown with the editor they already use (Obsidian, Jekyll, Hugo, Eleventy, Astro, or a converter like `opmlToMarkdown`) and want their words to arrive intact and link to other Markdown pages. Today that is a small community growing around the Web of Markdown proposal (Dave Winer, Andrew Shell, Dirk Primbs). Interop with what they publish is the first measure of success.

## Core Value Proposition
Read any Markdown on the web exactly as the writer wrote it, presented the way you like to read, with nothing else running.

## Direction
Each phase has its own plan. This is the order, not a commitment to dates.
1. **Local browsing** (built): addresses, links, back/forward, History, bundled reading fonts.
2. **Remote browsing**, in two parts:
   - **2a, remote documents** (built): `http(s)` with an `Accept` header that prefers Markdown, redirects, and links between `.md` pages across sites. Raw HTML is stripped (ADR-002); fetching uses ureq (ADR-003).
   - **2b, images** (built): local and remote Markdown images, drawn in the page, with a Web images setting (automatic, on click, off). ADR-004.
   - **2c, settings and home** (built): a Settings panel (font, images, home page, and a light, dark or system palette), a home page and a bundled welcome page.
   - **2d, Markdown fallbacks** (built): when a page isn't Markdown, try its `Link` alternate (same host), then the `.md` sibling (`/post` → `/post.md`), and show the address found in the address bar (no banner; Ctrl/Cmd+Shift+O opens the address asked for in the system browser). Links in a page take the same path. `llms.txt` is an explicit button, never a silent substitute. ADR-005; plan in `vector/plans/phase-2d-markdown-fallbacks.md`. Scanning HTML for `<link rel="alternate">` is left out.
3. **Shared front matter** (built): a byline from `author`, `pubDate` and the `source` site name, previous/next navigation from `urlPrev` and `urlNext` (links and Ctrl+[ / Ctrl+]), `description`, and an `enclosure` link line (an ordinary link: not Markdown, so it ends in an offer of the system browser). `image`, `inlineImage` and `metaImage` are parsed and draw nothing beyond the body's images. Unknown keys draw nothing, but any value can be placed in the text with a `{{page.name}}` macro (the charter's, as bonBon does it): `pubDate` reads as a date, a macro in code or with no value stays as written, and a page that places its own author, date or site gets no byline of ours. ADR-006; plan in `vector/plans/phase-3-shared-front-matter.md`.
4. **Reader controls** (built): text size (12 to 32 px in steps of 2; Ctrl+= , Ctrl+- and Ctrl+0), three spacings (Compact, Comfortable, Spacious), seven ready-made appearances (Sepia, Paper green, Rose, Night, Solarized dark, Nord and High contrast, all AA), and a Custom appearance where the reader types page, text and link colours (applied on Enter or Tab) and the rest are derived. A set whose text or links fall below WCAG AA on the page is refused. Reset puts size and spacing back. ADR-007; plan in `vector/plans/phase-4-reader-controls.md`. Column width stays out.
5. **Keyboard access** (built): the page and every control can be reached and used from the keyboard: Tab through links, Enter, scroll keys, Up and Down on choices, a visible focus ring, chrome text sizes as tokens, a 620 by 360 minimum window and panels that give way. Screen readers are not supported (iced has no accessibility tree). ADR-008; plan in `vector/plans/phase-5-keyboard-access.md`.
6. **Source view** (built): Ctrl/Cmd+U or the source button (a code icon) shows a page's own Markdown, front matter included, in the same view, in the reader's font, size and colours; Esc, the same button (now a page icon) or navigating returns. It is a lens, not a History entry or a setting. ADR-011; plan in `vector/plans/source-view.md`.
7. **Image sizing** (built): images stay stacked in the page and are scaled down, shape kept, to fit the column and a maximum height of 30 times the text size (540 px by default), so a tall image can't fill the window above a post's first line. Not floated: the float on scripting.com is that site's HTML and CSS, and its Markdown encodes none. ADR-012; plan in `vector/plans/image-max-height.md`.
8. **About page** (built): a built-in page, `about:mdbrowser`, with the version and build, the licence and font credits, what the app sends and stores, the keyboard shortcuts and a short FAQ. It is a page like any other (the reader's look, Back, Source), reached from the top of Settings, F1, Ctrl/Cmd+? and a link on the welcome page, and it is not a History entry. No native menu: ADR-013. No build is distributed before the licence notices ship with it.
9. **Bookmarks** (built): the charter's bookmarks menu, drawn as a side panel that shares History's side. ☆ in the toolbar or Ctrl/Cmd+D keeps the shown page (a page History records: not Welcome, About or an error) with its title; Ctrl/Cmd+B shows the panel. The reader's own order: new ones go at the end, ↑ and ↓ move one (the keyboard follows it), × removes it. Saved as `bookmarks.json`, apart from History. No folders, tags or renaming.
10. **Toolbar icons** (built): the charter's Font Awesome icons. Back, Forward, Reload, the source toggle (code, or file-lines in the source view), Home, the bookmark star, Bookmarks, History and Settings, and the Bookmarks panel's move and remove buttons, are icons from Font Awesome Free 7.3.1, bundled unmodified (OFL). Each icon has a tooltip with its shortcut, and the status line names the focused one, since a tooltip shows only under the mouse. ADR-016.
11. **Discovery**: `llms.txt` as a site index (beyond the 2d fallback), RSS 2.0 feeds and OPML. The charter's `/.well-known/toc.opml` (arrows), `bonbon.json` (live updates) and reader scripting are gaps tracked in `docs/bonbon-charter.md`; `toc.opml` is left "Not yet".

Downloadable apps for Linux, Windows and macOS, so non-technical readers can install without building from source, come after phase 5 (decided 2026-10-29). The plan is in `vector/plans/release-distribution.md`, and the approach is ADR-009 (cargo-packager, unsigned, GitHub Releases). Packaging and the release workflow are built; the first release candidate is not yet tagged.

## What This Is Not
- Not an HTML browser. Nothing is ever converted to HTML, and HTML files are not rendered. Every web link is tried in the app, which looks for its Markdown (ADR-005); a page with none gets an error and an offer of the system browser. Only mail leaves the app, after the reader agrees.
- Not an app platform. Documents carry no styling beyond Markdown's own emphasis, and no scripts. The web of Markdown is for writing and reading only.
- Not a new format. We adopt the community's conventions rather than inventing our own front matter, discovery or link rules.
- Not a tabbed browser. One page per window; Back, Forward, History and Bookmarks are how a reader returns (ADR-017).
- Not an editor (at least not yet). Writers keep their own tools.
- Not a webview wrapper. No Chromium, WebKit or DOM in the rendering path.

# Design Principles
1. **The parse tree is the document.** The CommonMark/GFM tree is the document model, the way the DOM is for the web. Nothing downstream ever sees HTML.
2. **The reader owns the presentation.** Documents bring content, and the browser brings all of the style. Font, size, spacing and colour belong to the reader. Raw HTML in a document is never interpreted: its tags are stripped and the text between them is kept (ADR-002).
3. **Borrow the hard primitives, own the engine.** Parsing, text shaping and windowing come from libraries. The flow from tree to layout, and selection, are ours.
4. **Interop before invention.** Where the community has a convention (RSS 2.0 field names, `urlPrev`/`urlNext`, `llms.txt`, GitHub heading slugs), use it as-is. Follow the [rules for standards-makers](https://this.how/standards/). Ignore what we don't understand instead of failing on it.
5. **Writing and reading only.** Every feature should help someone read what was written or get to the next thing to read. Anything that turns a document into an application doesn't belong here.

# Constraints
- No HTML, DOM or webview anywhere in the rendering path.
- Local files and `http(s)` only. Pages are fetched with an `Accept` header that prefers Markdown, without cookies, and a web page can't reach the reader's disk or local network (ADR-003).
- Reading fonts are bundled with the app, not resolved from the host (spike finding 1).
- Front matter is YAML. Keys we don't recognise are ignored, and malformed front matter never stops a document from rendering.
- Writers get no control over appearance. A document can't choose its font, colour or layout.

# Quality Gates

## Definition of Done
- [ ] Tests written first and passing; `cargo test && cargo build && cargo clippy --all-targets -- -D warnings && cargo fmt --check` green.
- [ ] Acceptance scenarios in `features/` for the behaviour pass.
- [ ] User-facing strings in `content`, and visual values in `theme`.

## Ship Criteria
First public release:
- [x] Browses local files and `http(s)` Markdown, including relative links between `.md` pages on different sites. (Phase 2a, 2026-10-29.)
- [ ] Renders the markdownWeb examples 0–8 and the scripting.com archive with no crashes, no HTML interpreted, and images shown.
- [x] Shows title, author and date from front matter, and follows `urlPrev` and `urlNext`. (Phase 3, 2026-10-30.)
- [ ] The reader can set typeface, text size, spacing and a light or dark palette, and the choices persist.
- [ ] Opening a typical post takes under 250 ms on a local file. Scrolling and resizing don't stutter.
- [ ] Builds and passes CI on Linux. macOS and Windows build in CI.
- [x] Downloadable installers (v0.1.0): unsigned packages for Linux (x64 and ARM64, `.deb` and AppImage), Windows x64 and macOS (universal) come from a GitHub Release. On each system, following the README's steps installs the app, and the welcome page's link to a live Markdown site loads over `https` and renders with images (ADR-009).
- [ ] Later, not required for v0.1: code-signed and notarised installers, so the OS warnings go away.

# Knowledge Map

## Key Assumptions
Detail and test methods are in `vector/research/assumptions/`.
1. **ASM-001.** Enough content is published as Markdown to make browsing worthwhile. *Hypothesis, medium confidence:* the scripting.com archive (2017–2026) and community sites exist, but the community is small.
2. **ASM-002.** A purpose-built layout engine for Markdown's closed set of node types gives reading quality equal to or better than HTML rendering. *Testing:* spike and phase 1 screenshots. Next, compare against the markdownWeb examples.
3. **ASM-003.** Re-layout and painting stay smooth for 200 KB+ documents. *Testing:* a full re-layout of the 206 KB spec takes 150–230 ms, so resizes wait until the width settles. Blog posts are far smaller.
4. **ASM-004.** Writers and tools converge on the RSS 2.0-derived front matter vocabulary. *Hypothesis, low confidence:* only one corpus uses it, and it is undocumented.
5. **ASM-005.** Readers want full control of appearance and don't miss writer styling. *Hypothesis, medium confidence.*
6. **ASM-006.** Discovery works through `llms.txt`, RSS 2.0 and OPML without a new protocol. *Hypothesis, low confidence.*

## Open Questions
How mdBrowser stands against each clause of bonBon's charter, including the charter items still to be decided, is in [docs/bonbon-charter.md](docs/bonbon-charter.md). Update it when one of these questions is settled.

- ~~HTML in documents: strip it or show it literally?~~ Resolved by ADR-002 (2026-10-29): strip tags, comments and declarations, and keep the text between them, matching markdownWeb.
- **Image semantics.** What exactly do `image`, `inlineImage` and `metaImage` mean, and where should each appear? They are undocumented, so ask in markdownWeb issue #1. Until it is answered they are parsed and draw nothing beyond the body's own images (ADR-006): in the corpus `image` and `inlineImage` repeat a body image, and `metaImage` is in no body.
- ~~Remote images: load, click-to-load, or block?~~ Resolved in phase 2b (2026-10-29): load automatically by default, with "on click" and "off" in the Web images menu.
- ~~**Leading images and tall images.**~~ Resolved 2026-11-03 (ADR-012): images stay stacked, and a shown image is scaled down to a maximum height of 30 times the text size. The float on scripting.com is the site's CSS (`imgRightMargin`, `float: right`); the archive's Markdown has the image at the start of the paragraph and an `image` front matter field, and no float, so stacking reads it faithfully. Still unmeasured: how many archive posts have a leading or a tall image. A way to open a capped image larger would be its own decision (ADR-010's consent rule).
- **Marking plain `http`.** The address bar shows the full URL with its scheme, but nothing labels an `http` page as not secure. Is a label worth adding?
- ~~**Certificate failures.**~~ Resolved 2026-11-26: a certificate that isn't valid for the site gets its own `certificate` error, and timeouts (`timedOut`) and names that don't resolve (`noSuchSite`) are told apart from `unreachable`. HTTP errors name their status ("The site answered 403 Forbidden."); 401 and 403 get `needsSignIn` with the system browser offered, 429 and 503 `busy`, other 4xx `refused`.
- **Bookmarks as OPML.** Import and export bookmarks as an OPML outline, so they travel to and from outliners and feed readers? Open: whether folders come with it (OPML nests), and whether an OPML file on the web can be opened as a list of bookmarks. Deferred 2026-11-27 until readers ask.
- **Markdown error pages.** When an error response is `text/markdown` (a site's own 404 page, say), show its body as the page, with the status in the chrome? That would be the server's own words, as bonBon's charter asks. Open: whether it enters History, what Reload does, and a size limit. Rare until Markdown sites serve Markdown error pages.
- ~~Enclosures: link out or play?~~ Resolved by ADR-006 (2026-10-30): a link line, not a player. Playing in the browser would need its own ADR.
- ~~Fallbacks from non-Markdown pages (phase 2d).~~ Resolved by ADR-005 (2026-10-29): `Link` alternate, then the `.md` sibling; the address bar and History hold the shown URL; `llms.txt` is only offered. Still open: scanning `<link rel="alternate">` in HTML (needs its own ADR). Example to test against: `every.to/context-window/…` and the same URL with `.md`.
- **macOS "Open with".** winit 0.30.x never passes on the file a Mac user opened (it arrives as an Apple Event), so a `.md` association would open the app without the file. Fixing it needs a small Objective-C hook (`unsafe`, so an ADR) or a newer winit. Check the winit version iced resolves first.
- **Opening files without typing a path.** Drag-and-drop onto the window is small (iced reports `FileDropped`). A file dialog needs a new dependency and an ADR. Mac readers have neither until one of them exists.
- **Code signing and notarisation.** When, and with which certificates? Unsigned installers lose some readers at the OS warning.
- **Other Linux packages.** An AUR package (`mdbrowser-bin`), Flatpak or RPM, if readers ask.
- **AppImage and `libfuse2`.** The v0.1.0-rc.1 AppImage ran on an Arch system with only `libfuse3`, so the README has no `libfuse2` note. It has not been tried on a clean Ubuntu; add a note if a reader reports it failing to start.
- **Which discovery convention comes first?** `llms.txt`, a post's `source` feed, or OPML?
- **Accept `text/x-opml` once OPML is read.** bonBon sends `Accept: text/markdown, text/x-opml`. We leave OPML out of our `Accept` until we can read it, so a server offering both formats doesn't send us something we refuse. Add it in the change that reads OPML (see `/.well-known/toc.opml`, the "Table of contents" row of [docs/bonbon-charter.md](docs/bonbon-charter.md); left "Not yet" 2026-12-19).
- **Interop with other Markdown-web browsers.** Should we share a test corpus, for example with Andrew Shell's browser?
- Live updates over WebSockets: noted in INT-001 and not yet in scope. The charter's `/.well-known/bonbon.json` `urlUpdateSocket` is the same thing; left "Not yet" 2026-12-19 (see [docs/bonbon-charter.md](docs/bonbon-charter.md)).
- **Reader scripting: does it belong here, and in what form?** The charter says the reader, not the page, may "automate and add new features" and names no mechanism. Pages stay unable to run anything either way. The options (an embedded scripting language, command-line or file-based automation, or none) each cost something against the no-webview, small-app direction. Left "Not yet" 2026-12-19; see [docs/bonbon-charter.md](docs/bonbon-charter.md).
- ~~How should in-page anchors map to headings (slug rules)?~~ Resolved in phase 1: GitHub-style slugs (`model::slug`), so anchors written for GitHub work unchanged.

## Research Status
| Artifact | Status | Location |
|----------|--------|----------|
| Rendering spike | Done (2026-10-28) | `./vector/research/2026-10-28-spike-findings.md` |
| Phase 1 (local browsing) | Built (2026-10-28) | `features/browse.feature`, `features/reading.feature` |
| Phase 2a (remote documents) | Built (2026-10-29) | `features/remote.feature`, `vector/plans/phase-2a-remote-documents.md` |
| Phase 2b (images) | Built (2026-10-29) | `features/images.feature`, `vector/plans/phase-2b-images.md` |
| Phase 2c (settings and home) | Built (2026-10-29) | `features/settings.feature`, `vector/plans/phase-2c-settings-and-home.md` |
| Phase 2d (Markdown fallbacks) | Built (2026-10-29) | `features/fallbacks.feature`, `vector/plans/phase-2d-markdown-fallbacks.md` |
| Phase 3 (shared front matter) | Built (2026-10-30) | `features/frontmatter.feature`, `vector/plans/phase-3-shared-front-matter.md` |
| Phase 4 (reader controls) | Built (2026-10-30) | `features/reader-controls.feature`, `vector/plans/phase-4-reader-controls.md` |
| Phase 5 (keyboard access) | Built (2026-10-30) | `features/keyboard-access.feature`, `vector/plans/phase-5-keyboard-access.md` |
| Interviews | 1, draft. The markdownWeb readme was treated as a transcript: a published manifesto, not a live session. | `./vector/research/interviews/INT-001.json` |
| Assumptions | 6, draft | `./vector/research/assumptions/` |
| Community examples | In the corpus (examples 0–8 and three extras), indexed by `corpus/examples.md` | `./corpus/markdownweb/`, [scripting/markdownWeb examples](https://github.com/scripting/markdownWeb/blob/main/examples/readme.md) |
