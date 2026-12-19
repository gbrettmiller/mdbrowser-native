# mdBrowser and the bonBon charter

[bonBon](https://github.com/scripting/bonBon) is Dave Winer's browser for the web of Markdown. Its [charter](https://github.com/scripting/bonBon/blob/main/docs/charter.md) is the first public statement of what a Markdown browser should be, so it is the standard many people will measure a Markdown browser against. This page goes through the charter clause by clause and says what mdBrowser does with each one.

This page compares against the charter as of bonBon commit `25ff997` (17 November 2026).

## Where we stand

We started building mdBrowser before the charter was published, so the two browsers grew up separately. They agree on the core: a page is a Markdown file fetched by URL, it can't style itself or run scripts, and the reader decides how it looks.

Where mdBrowser differs, the difference is deliberate. It isn't a judgement of bonBon's choices. It is our approach to the same problem: building a Markdown browser that never turns a page into HTML (ADR-001). We treat the charter as a reference, not a spec, and each difference below gives its reason.

### Status

| Status | Meaning |
|---|---|
| **As chartered** | Built the way the charter describes |
| **Differently** | Built, on purpose not the charter's way; the reason is given |
| **Proposed** | Decided in an ADR that is proposed but not yet built |
| **Open** | Recorded as an open question in [VECTOR.md](../VECTOR.md#open-questions) |
| **Not yet** | Not yet decided or built |

ADRs are in [`vector/decisions/`](../vector/decisions/), and behaviour is specified in [`features/`](../features/).

## Summary

| Charter section | mdBrowser |
|---|---|
| What it is | As chartered |
| What a page is | As chartered |
| User in control | Appearance: built differently. Automation: not yet |
| How a page is identified | Partly as chartered, partly differently, one proposed |
| Images | As chartered |
| The shell | As chartered, except tabs: differently |
| Front matter | As chartered, except that a title macro isn't a link |
| Stylesheets | Differently; reading styles proposed |
| Table of contents | Not yet |
| What a site says about itself | Not yet |
| Replaceable parts | Interpreter and runtime: differently |
| Source of truth | As chartered |

## Clause by clause

### What it is

> A browser for a web made of Markdown files. It is a pure reading environment: the writer's words, with nothing between them and the reader.

**As chartered.** This is mdBrowser's core value too: read any Markdown on the web as the writer wrote it, the way you like to read, with nothing else running.

### What a page is

> A page is a Markdown file, fetched by URL.

**As chartered.** mdBrowser also opens local files by path.

> Any HTML in the file is stripped before rendering.

**As chartered.** Tags, comments and declarations are stripped, and the text between them is kept, as markdownWeb does. [ADR-002](../vector/decisions/ADR-002-strip-raw-html.md).

> No CSS. A page can't style itself. The browser decides how it looks.
>
> No JavaScript. A page is just a document to be read, not an app.

**As chartered.** mdBrowser never produces HTML, so there is nothing for CSS or a script to attach to. [ADR-001](../vector/decisions/ADR-001-native-rendering-own-layout-engine.md).

> Both HTTP and HTTPS are supported

**As chartered.** [ADR-003](../vector/decisions/ADR-003-http-client.md).

### User in control

> The content has no power over CSS and JavaScript, but the user has full access to change the appearance, and even automate and add new features.

**Appearance: differently.** The reader controls typeface, text size, spacing and colours (seven ready-made appearances, or their own colours), through Settings rather than stylesheets. See [Stylesheets](#stylesheets). [ADR-007](../vector/decisions/ADR-007-reader-controls.md).

**Automation and new features: not yet.** The charter promises only that the reader, never the page, may automate the browser and add features through programming; Dave's introduction says "we will add features that let the reader add functionality to the browser via programming." It names no mechanism, so there is nothing to match. **Open:** whether reader scripting belongs in mdBrowser, and in what form, is a design question recorded in [VECTOR.md](../VECTOR.md#open-questions); left "Not yet" 2026-12-19.

### How a page is identified

> The browser sends Accept: text/markdown, text/x-opml with every request for a page, so a server can return Markdown to this browser and HTML to others from the same URL.

**Differently.** mdBrowser sends `Accept: text/markdown, text/x-markdown;q=0.9, text/plain;q=0.5, */*;q=0.1`. It also asks for `text/x-markdown` and `text/plain`, since many hosts serve `.md` files as plain text. It leaves out `text/x-opml` because it can't yet read OPML, and a server offering both formats might send what it would then refuse. **Open:** add `text/x-opml` in the change that reads OPML.

> If the server says the content type is text/markdown, it's a page.
>
> If the server says text/plain or a generic binary type, and the path ends in .md or .markdown, it's a page.

**As chartered.** `text/x-markdown` is a page too, and so is a `text/plain` `llms.txt`.

> If the server returns HTML or XML, the browser shows the source, as text. A link to an HTML page, clicked in a page, opens in the reader's historic browser.

**Differently.** mdBrowser looks for the page's Markdown instead. It tries the response's `Link: rel="alternate"` Markdown version, then the `.md` sibling (`/post` → `/post.md`). It shows what it finds, with the found address in the address bar ([ADR-005](../vector/decisions/ADR-005-markdown-fallbacks.md)). If there is none, it says the page isn't Markdown and offers the system browser, or the site's `llms.txt` if it has one. Links are tried in the app first, and leaving it is the reader's explicit step ([ADR-010](../vector/decisions/ADR-010-web-links-open-in-the-app.md)). Reason: most links to Markdown-publishing sites point at the HTML page, and their Markdown is usually one step away. HTML source isn't something the reader came to read.

> If the server returns a picture, the browser shows the picture.

**Proposed.** Today a picture opened as a page gets the "isn't Markdown" message and an offer of the system browser. [ADR-015](../vector/decisions/ADR-015-picture-pages.md) shows it as a picture page.

> Anything else is a file, offered for download.

**Differently.** mdBrowser says it's a file and hands it to the system browser to download, rather than downloading itself. Reason: a download manager is outside a reading app.

> If the page can't be had, a dialog says why, in the server's words when it gave any.

**Differently.** The reason is shown in the window, where the page would be, rather than in a dialog, with a hint at what to try. HTTP errors name their status ("The site answered 403 Forbidden."), and sign-in, refused, busy, timeout, unknown site and certificate failures each have their own message. **Open:** when an error response is itself Markdown (a site's own 404 page), show its body as the page. That would be the server's own words.

### Images

> Images are allowed and are included in the page.
>
> Formats: PNG, JPEG, GIF, WebP. No SVG.
>
> The format is determined by the image file's actual content, not its extension.

**As chartered.** Web images can also be set to load on click, or not at all. Tall images are scaled to fit. [ADR-004](../vector/decisions/ADR-004-images.md), [ADR-012](../vector/decisions/ADR-012-image-max-height.md).

### The shell

> Markdown inside the shell, around the edges there is an address bar, history and bookmarks menus, and icons in the browser chrome. Icons come from Font Awesome.

**As chartered.** History and Bookmarks are side panels rather than menus. Bookmarks keep the reader's own order. The toolbar icons are Font Awesome Free, bundled. [ADR-016](../vector/decisions/ADR-016-font-awesome-icons.md).

> Tabs. Each tab holds one page. Clicking a link opens it in the same tab; Cmd-click opens it in a new tab.

**Differently.** mdBrowser has one page per window and no tabs. A link opens in the same window. Reason: the app is for reading one page at a time, and Back, Forward, History and Bookmarks cover returning to a page. [ADR-017](../vector/decisions/ADR-017-one-page-per-window.md).

### Front matter

> A page can begin with a block of YAML between two lines of three dashes. It holds facts about the page: title, author, pubDate, description, and whatever else the writer wants there.
>
> It isn't part of the text. It comes off before the Markdown is rendered.

**As chartered.** mdBrowser also uses the community vocabulary: a byline from `author`, `pubDate` and `source`, the `description`, previous and next links from `urlPrev` and `urlNext`, and an `enclosure` link. [ADR-006](../vector/decisions/ADR-006-shared-front-matter.md).

> In the text, {{page.title}} is replaced with the title from the front matter, and the same for any other value.

**As chartered.** Any front matter value can be placed, `source.title` and other nested keys included, and the value goes in as text, never as Markdown. `pubDate` reads as a date, as in the byline. A macro in code, or for a value the page doesn't have, is shown as written. A page that places its own author, date or site gets no byline of ours, so a page written for bonBon's macros doesn't say it twice. One difference: bonBon turns a title macro into a link when the front matter has a `link`; mdBrowser doesn't read `link`. [ADR-006](../vector/decisions/ADR-006-shared-front-matter.md), amendment of 2026-12-18.

### Stylesheets

> The reader chooses how pages look, from the stylesheets that come with the browser.
>
> The reader can add stylesheets of their own.

**Differently.** mdBrowser has no CSS engine, so there are no stylesheets ([ADR-001](../vector/decisions/ADR-001-native-rendering-own-layout-engine.md)). The reader chooses from bundled reading fonts, seven appearances, three spacings and a range of text sizes, and can type their own colours. Sets that fall below WCAG AA contrast are refused ([ADR-007](../vector/decisions/ADR-007-reader-controls.md)). **Proposed:** [ADR-014](../vector/decisions/ADR-014-reading-styles-with-overrides.md) adds named reading styles, complete looks the reader picks first and adjusts afterwards, modelled on bonBon's five stylesheets.

### Table of contents

> A site can have a table of contents, an OPML outline at /.well-known/toc.opml.
>
> When a site has one, the browser shows arrows on each page that go to the page before it and the page after it.

**Not yet.** mdBrowser already shows previous and next links when a page's front matter has `urlPrev` and `urlNext`.

### What a site says about itself

> A site can have a file of settings at /.well-known/bonbon.json.
>
> One of them says where the browser can listen for changes. When a page changes on the server, it's updated in the window.

**Not yet.** Left as it is on 19 December 2026. Only one site serves the file today ([dave.writersweb.org/scripting](https://dave.writersweb.org/scripting/.well-known/bonbon.json), with `urlUpdateSocket`, `urlSearch` and `urlMirrorOf`), and mdBrowser has no WebSocket client, so building it means a new dependency, a licence check and an ADR. It would work as bonBon's does: find the nearest `.well-known/bonbon.json` for the page's folder, open a WebSocket to `urlUpdateSocket`, send `watch <page address>`, and refetch the page (keeping the reader's place) when the server sends `update` and that address.

### Replaceable parts

> The Markdown interpreter
>
> * The shell talks to it through a small defined interface, so a different one can be dropped in.
> * We use standard open source packages for converting Markdown to HTML, and there will be an API that allows other software to handle the conversion.

**Differently.** mdBrowser parses with pulldown-cmark straight into its own document tree, never into HTML ([ADR-001](../vector/decisions/ADR-001-native-rendering-own-layout-engine.md)). Reason: there is no HTML conversion to replace or to hand to other software, so the charter's interface and API have nothing to attach to. The parser is an implementation detail, not a published extension point.

> Our runtime engine
>
> * We build on Electron with a pinned Chromium, used only for display.
> * We don't update it on Google's schedule, and it can be swapped out later.

**Differently.** There is no Electron, Chromium or webview. mdBrowser is a native Rust app built on iced, and draws each page with its own layout engine. Reason: a browser that only reads Markdown shouldn't carry an HTML engine, and drawing from the parse tree lets the reader's settings decide everything about how the page looks. [ADR-001](../vector/decisions/ADR-001-native-rendering-own-layout-engine.md).

### Source of truth

> The source of truth is the web. When a question comes up about how the browser should behave, the answer is what the web does.

**As chartered.** mdBrowser adopts existing web and community conventions rather than inventing its own: `Accept` negotiation, `Link` alternates, `llms.txt`, markdownWeb front matter and GitHub-style heading anchors.

## Beyond the charter

mdBrowser also does some things the charter doesn't cover:

- **Source view.** Ctrl/Cmd+U shows the page's own Markdown, front matter included. [ADR-011](../vector/decisions/ADR-011-source-view.md).
- **Keyboard access.** Every control and link can be reached from the keyboard. [ADR-008](../vector/decisions/ADR-008-keyboard-access.md).
- **Local network protection.** A page on the web can't make the browser fetch from the reader's own disk or network. [ADR-003](../vector/decisions/ADR-003-http-client.md), [ADR-004](../vector/decisions/ADR-004-images.md).

## Keeping this current

When a change moves a charter clause from one status to another, update this page in the same pull request. When the charter changes, re-read it and update the commit noted at the top.
