/**
 * Which layout the window is currently wide enough for.
 *
 * One breakpoint, defined once. Components take the answer as a `phone` prop
 * rather than each repeating the query in their own `@media` block: Svelte
 * scopes component styles, so an ancestor class cannot reach into a child
 * without `:global()`, and four copies of one breakpoint string is a bug
 * waiting for someone to change three of them.
 */

/**
 * The second clause is not redundant. A phone held in landscape is 926pt wide
 * on an iPhone 12 Pro Max, which clears any sane width breakpoint and would
 * hand a playing session the desktop sidebar layout halfway through. Keying
 * the fallback on a coarse pointer and a short viewport catches that without
 * catching an iPad, which is 768pt tall in landscape.
 */
export const PHONE_QUERY =
  "(max-width: 768px), (pointer: coarse) and (max-height: 500px)";

const query = window.matchMedia(PHONE_QUERY);

// One listener for the module. Callers read `isPhone()`, which is reactive, so
// there is no reason for each of them to register their own.
let phone = $state(query.matches);
query.addEventListener("change", (e) => {
  phone = e.matches;
});

/** True when the window should use the phone layout. Reactive. */
export function isPhone(): boolean {
  return phone;
}
