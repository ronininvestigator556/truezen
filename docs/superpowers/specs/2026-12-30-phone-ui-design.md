# Phone UI for TrueZen on iOS

**Date:** 2026-12-30
**Size:** small change — CSS and shell layout, no Rust, no new dependencies

## Intent

TrueZen now builds, signs, installs and plays on a physical iPhone, including
with the screen locked. What it does not do is look like a phone app: the
layout is fixed desktop throughout, with no media queries anywhere in `src/`.

The phone is a **player**; the Mac is the **studio**. On the phone you choose a
preset, start it, and put the phone down — usually to shut your eyes or go to
sleep. Building a layer rack and a drag-to-edit timeline for touch solves a
problem that does not exist.

## Goals

- One of Play, Presets and Journal on screen at a time, below the breakpoint.
- The view switcher within thumb reach.
- Tap targets no smaller than 44pt.
- The desktop layout byte-for-byte unchanged above the breakpoint.
- Ships to Mac and iPhone from one codebase, one build.

## Non-goals

- **The Lab on the phone.** Hidden below the breakpoint, not reflowed.
  Redesigning drag-to-edit curves for touch is its own project.
- **Lock-screen and Control Center transport.** Agreed as the next piece of
  work, not this one. It needs `MPRemoteCommandCenter` and
  `MPNowPlayingInfoCenter`, so Rust and another iOS framework — a different
  kind of change from this one, which is layout only.
- **Landscape and iPad layouts.** Portrait is how the phone gets used.
  Landscape must not break; it does not get tuned.

## Anti-goals

Things that would make this a failure even if it worked:

- Any regression to the desktop layout, which is in daily use.
- A second shell to keep in step with the first.
- A phone layout that needs its own build, target or entry point.

## Constraints

- Svelte 5 runes, Vite, no CSS framework. No new dependencies.
- Renders in the iOS `WKWebView`, not Safari proper.
- `App.svelte` is 1010 lines with shell logic and styles interleaved; the
  phone and desktop chrome will sit next to each other in that one file.

## Approaches

**A — a breakpoint inside the existing components. Chosen.**
One `@media` boundary. The shell grid collapses, the nav moves to the bottom,
Presets becomes a full-screen view, the Lab tab hides. Markup stays shared.
Smallest diff, desktop untouched, one codebase. The Play view already works at
phone width, so the only structural changes are the shell grid and where the
nav sits. Costs: phone and desktop chrome interleaved in `App.svelte`.

**B — a separate phone shell** chosen by viewport width, reusing `PlayView`,
`PresetBrowser` and `JournalView` unchanged. Lets the phone diverge freely
later — sheets, transitions, gesture nav — at zero risk to the desktop.
Rejected: the banners, error handling, rate prompt and session state all live
in `App.svelte`, so every future feature gets wired twice and the two shells
drift. Buys divergence that has not been asked for and charges rent for it.

**C — rebuild mobile-first, desktop as the enhanced case.** The honest
long-term answer. Rejected now: it puts a desktop app in daily use at risk to
solve a problem that does not exist yet.

## The design

**Breakpoint: `max-width: 768px`.** Below it, phone layout. The iPhone 12 Pro
Max is 428pt wide, so this clears it comfortably and keeps iPads on desktop.

**Shell.** `main` collapses from `grid-template-columns: 290px 1fr`
(`App.svelte:810`) to a single column. The header keeps the brand and the
status chrome — recording indicator, device selector, banners — compressed.
The view switcher leaves the header for a fixed bottom bar.

**Presets becomes a view.** On the desktop the preset browser is a permanent
sidebar, so it is not one of the views. On the phone it is: `View` gains a
`"presets"` member. Full-screen scrolling list, search sticky at the top,
each row keeping its name, duration and headphones warning. Choosing a preset
loads it and switches to Play — on a phone you picked it in order to play it.

**Play.** Same component. The ring scales to the viewport instead of its fixed
280px, Play goes full-width, and the controls get phone-sized padding.

**Journal.** Already a list. Single column and padding only.

**Bottom bar.** Play · Presets · Journal, fixed, sitting above
`env(safe-area-inset-bottom)` so it clears the home indicator.

### Three things the code forces

1. **`index.html` needs `viewport-fit=cover`.** Without it
   `env(safe-area-inset-*)` resolves to zero and the bottom bar sits under the
   home indicator. The current meta tag is plain `width=device-width,
   initial-scale=1.0`.

2. **The persisted view must fall back.** `App.svelte:71` restores the last
   view from `localStorage`, accepting `"lab"`. With the Lab hidden on the
   phone, a restored `"lab"` would show a view with no way to leave it. Below
   the breakpoint it falls back to Play.

3. **`replaySession` jumps to the Lab** (`App.svelte:384`) when you replay a
   journal session. On the phone that is a dead end; it goes to Play instead.
   Replaying a session on a phone means playing it, not editing it.

### Empty state

The placeholder text names Play and Lab and describes the layer rack. Below
the breakpoint it needs a variant that does not point at a view that is not
there, and that says the Lab lives on the desktop.

## Left to the builder

- Exact spacing, type scale and ring diameter at phone width.
- Whether the bottom bar uses icons, labels or both — labels are the safer
  default at three items.
- How the header compresses: which status chrome stays visible and which
  collapses.
