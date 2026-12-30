/**
 * Which views exist, and which of them a given layout can actually show.
 *
 * `presets` is the phone's odd one out. Above the breakpoint the preset
 * browser is a permanent sidebar sitting beside whichever view is on screen,
 * so it is not a view at all; below it the sidebar is gone and the list
 * becomes a view of its own. `lab` is the mirror image: it exists only above
 * the breakpoint, because a layer rack and a drag-to-edit timeline are not
 * things to build for a thumb.
 *
 * That makes two views that can stop existing under the user, either because
 * the window was dragged across the breakpoint or because the last view was
 * restored from a previous run at a different size. Both cases land here.
 */
export type View = "play" | "lab" | "journal" | "presets";

const VIEWS: readonly string[] = ["play", "lab", "journal", "presets"];

/** Whether this layout can show this view at all. */
function reachable(view: View, phone: boolean): boolean {
  if (view === "lab") return !phone;
  if (view === "presets") return phone;
  return true;
}

/**
 * The view to show after the breakpoint has been crossed.
 *
 * Without this, narrowing the window while the Lab is open hides the Lab's
 * nav entry and leaves the Lab itself on screen, with nothing to click to get
 * out of it.
 */
export function reconcileView(current: View, phone: boolean): View {
  return reachable(current, phone) ? current : "play";
}

/**
 * The view to open with, given whatever the last run saved.
 *
 * Anything unrecognised is Play — the saved value is whatever was in
 * localStorage, which is to say not to be trusted.
 */
export function restoreView(saved: string | null, phone: boolean): View {
  if (saved === null || !VIEWS.includes(saved)) return "play";
  return reconcileView(saved as View, phone);
}

/**
 * Where replaying a journal session lands.
 *
 * On the desktop that is the Lab, loaded with the session as it was, ready to
 * be picked apart. On a phone there is no Lab, and replaying a session there
 * means wanting to hear it again.
 */
export function replayTarget(phone: boolean): View {
  return phone ? "play" : "lab";
}
