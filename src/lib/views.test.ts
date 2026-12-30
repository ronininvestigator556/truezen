import { test } from "node:test";
import assert from "node:assert/strict";

import { reconcileView, replayTarget, restoreView } from "./views.ts";

test("an unrecognised saved view falls back to play", () => {
  assert.equal(restoreView(null, false), "play");
  assert.equal(restoreView("", false), "play");
  assert.equal(restoreView("nonsense", false), "play");
});

test("a saved view that exists on this layout is restored", () => {
  assert.equal(restoreView("journal", false), "journal");
  assert.equal(restoreView("journal", true), "journal");
  assert.equal(restoreView("lab", false), "lab");
  assert.equal(restoreView("presets", true), "presets");
});

test("a saved lab view does not strand a phone in a view it cannot leave", () => {
  assert.equal(restoreView("lab", true), "play");
});

test("a saved presets view falls back above the breakpoint, where it is a sidebar", () => {
  assert.equal(restoreView("presets", false), "play");
});

test("crossing the breakpoint leaves no unreachable view on screen", () => {
  assert.equal(reconcileView("lab", true), "play");
  assert.equal(reconcileView("presets", false), "play");
});

test("crossing the breakpoint leaves a still-valid view alone", () => {
  assert.equal(reconcileView("lab", false), "lab");
  assert.equal(reconcileView("presets", true), "presets");
  assert.equal(reconcileView("play", true), "play");
  assert.equal(reconcileView("play", false), "play");
  assert.equal(reconcileView("journal", true), "journal");
  assert.equal(reconcileView("journal", false), "journal");
});

test("replaying a session edits it on the desktop and plays it on a phone", () => {
  assert.equal(replayTarget(false), "lab");
  assert.equal(replayTarget(true), "play");
});

// The breakpoint lives in viewport.svelte.ts, which cannot be imported here:
// it is a runes module and it touches matchMedia at import time. The query
// text is worth pinning anyway, because the off-by-one is invisible.
test("the width clause excludes an iPad in portrait, which is exactly 768pt", async () => {
  const src = await import("node:fs/promises").then((fs) =>
    fs.readFile(new URL("./viewport.svelte.ts", import.meta.url), "utf8"),
  );
  assert.match(src, /max-width: 767px/);
  assert.doesNotMatch(src, /max-width: 768px/);
});
