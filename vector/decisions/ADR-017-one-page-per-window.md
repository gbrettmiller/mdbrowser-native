# ADR-017: One page per window; no tabs

**Date:** 2026-12-18
**Status:** accepted
**Deciders:** gBRETT (product owner)

## Context

bonBon's charter says: "Tabs. Each tab holds one page. Clicking a link opens it in the same tab; Cmd-click opens it in a new tab." mdBrowser has one page per window. `session::State` holds one `Navigation`, one `Status`, one `View` and one pending load. `docs/bonbon-charter.md` listed tabs as "not yet" while the charter gaps were worked through one at a time.

The charter is a reference, not a spec. The question is whether a browser for reading Markdown needs tabs at all.

## Decision Drivers

- Principle 5, writing and reading only: the app is for reading one page at a time. Tabs serve keeping many things open and switching between them, which is working, not reading.
- A small surface. Every control is something to reach by keyboard (ADR-008), draw at the minimum window size and test.
- Back, Forward, History and Bookmarks already cover returning to a page.
- gBRETT likes the single-page browser: a window shows one page, the way the first browsers did.

## Decision

**We will not build tabs.** A window holds one page. A link opens in the same window, whatever key or button is held.

## Consequences

**Positive:**
- `State` stays one navigation stack, one status and one view, so the reducer and its tests stay as they are.
- No tab strip, no tab shortcuts and no routing of load results to a tab.

**Negative:**
- A reader can't keep one page open while following a link from it. They go Back, or open another window.
- A clause of the charter is not followed, and the comparison page says so.

**Neutral:**
- Revisit only if readers ask for tabs, as with the system font picker.

## Alternatives Considered

### Option A: No tabs (chosen)

Pros and cons are above.

### Option B: Tabs, with Cmd-click opening a link in a new tab

As chartered. `State` would hold a list of tabs, each with its own navigation, status, view, scroll position and pending load, while History, Bookmarks, Settings and the image cache stay shared. A load result would be routed to its tab by `request_id`. It needs a tab strip, shortcuts (new, close, switch), a modifier-click and a keyboard route to open a link in a new tab (ADR-008). Rejected: it is a lot of surface for a way of working the app doesn't aim at.

### Option C: A second window instead of tabs

Open a link in a new window. Rejected for now: it needs multi-window state in the iced app, and the same question of whether the reader wants it.

## Related Decisions

- ADR-001: Native rendering. It is why the page is drawn by our own layout engine, one page per window.
- ADR-008: Keyboard access. Any new control, tabs included, has to be reachable from the keyboard.
