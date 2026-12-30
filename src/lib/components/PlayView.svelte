<script lang="ts">
  import NumberField from "./NumberField.svelte";
  import { clock } from "../curve";
  import { bandFor, type Meters, type Preset } from "../types";

  interface Props {
    /** Thumb-sized controls and a ring that scales to the screen. */
    phone?: boolean;
    preset: Preset;
    meters: Meters | null;
    masterGain: number;
    onplay: () => void;
    onstop: () => void;
    ongain: (v: number) => void;
    onseek: (s: number) => void;
  }
  let { preset, meters, masterGain, onplay, onstop, ongain, onseek, phone = false }: Props =
    $props();

  const R = 118;
  const C = 2 * Math.PI * R;

  let position = $derived(meters?.positionS ?? 0);
  let duration = $derived(meters?.durationS ?? 0);
  let playing = $derived(meters?.playing ?? false);
  let beat = $derived(meters?.beatHz ?? 0);
  let band = $derived(bandFor(beat));
  // An open-ended preset has no progress to show, so the ring stays full.
  let progress = $derived(duration > 0 ? Math.min(1, position / duration) : 1);
  let remaining = $derived(duration > 0 ? Math.max(0, duration - position) : 0);
</script>

<div class="play" class:phone>
  <div class="ring">
    <svg viewBox="0 0 280 280">
      <circle class="track" cx="140" cy="140" r={R} />
      <circle
        class="fill"
        class:idle={!playing}
        cx="140"
        cy="140"
        r={R}
        stroke-dasharray="{C * progress} {C}"
        transform="rotate(-90 140 140)"
      />
    </svg>

    <div class="center">
      <div class="hz mono">
        {beat.toFixed(2)}<small>Hz</small>
      </div>
      <div class="band" title={band.hint}>{band.name}</div>
      <div class="elapsed mono">
        {clock(position)}{#if duration > 0}<span class="of"> / {clock(duration)}</span>{/if}
      </div>
    </div>
  </div>

  <h1>{preset.name}</h1>
  <p class="desc">{preset.description}</p>

  <div class="controls">
    <button class="big" onclick={onplay}>{playing ? "Pause" : "Play"}</button>
    <button onclick={onstop}>Stop</button>
    <div class="gain">
      <NumberField
        label="Level"
        value={masterGain}
        min={0}
        max={1}
        step={0.005}
        decimals={3}
        onchange={ongain}
      />
    </div>
  </div>

  {#if duration > 0}
    <input
      class="scrub"
      type="range"
      min="0"
      max={duration}
      step="1"
      value={position}
      oninput={(e) => onseek(Number(e.currentTarget.value))}
    />
    <div class="left mono">
      {#if meters?.finished}
        session complete
      {:else}
        {clock(remaining)} remaining
      {/if}
    </div>
  {:else}
    <div class="left">runs until you stop it</div>
  {/if}
</div>

<style>
  .play {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
    height: 100%;
    padding: 20px;
    overflow-y: auto;
  }
  .ring {
    position: relative;
    width: 280px;
    height: 280px;
    flex-shrink: 0;
  }
  svg {
    width: 100%;
    height: 100%;
  }
  .track {
    fill: none;
    stroke: var(--line);
    stroke-width: 3;
  }
  .fill {
    fill: none;
    stroke: var(--accent);
    stroke-width: 3;
    stroke-linecap: round;
    transition: stroke-dasharray 0.3s linear, stroke 0.3s;
  }
  .fill.idle {
    stroke: var(--line-hi);
  }
  .center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 4px;
  }
  .hz {
    font-size: 46px;
    font-variant-numeric: tabular-nums;
    line-height: 1;
    letter-spacing: -0.02em;
  }
  .hz small {
    font-size: 15px;
    color: var(--muted);
    margin-left: 4px;
  }
  .band {
    font-size: 10px;
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: var(--accent);
  }
  .elapsed {
    font-size: 12px;
    color: var(--muted);
    margin-top: 6px;
  }
  .of {
    opacity: 0.6;
  }

  h1 {
    font-size: 19px;
    margin: 14px 0 0;
    font-weight: 600;
  }
  .desc {
    font-size: 12px;
    color: var(--muted);
    line-height: 1.6;
    max-width: 46ch;
    text-align: center;
    margin: 6px 0 0;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 18px;
  }
  .controls button {
    padding: 9px 18px;
    border-radius: 8px;
    border: 1px solid var(--line);
    background: var(--sunken);
    color: var(--fg);
    font-size: 12.5px;
    cursor: pointer;
  }
  .controls button:hover {
    border-color: var(--line-hi);
  }
  .big {
    min-width: 96px;
    border-color: var(--accent-dim) !important;
    color: var(--accent) !important;
  }
  .gain {
    width: 92px;
  }

  .scrub {
    width: min(440px, 100%);
    margin-top: 18px;
    accent-color: var(--accent);
  }
  .left {
    font-size: 11px;
    color: var(--muted);
    margin-top: 6px;
  }
  .mono {
    font-family: var(--mono);
  }

  /* ---- Phone layout ---- */
  .play.phone {
    justify-content: flex-start;
    padding: 8px 4px 0;
    gap: 2px;
  }
  .play.phone .ring svg {
    /* Inline by default, so its baseline gap made the ring a few pixels
       taller than wide and broke the aspect-ratio below. */
    display: block;
  }
  .play.phone .ring {
    /* The viewBox does the scaling, so the geometry constants stay put.
       Bounded by height as well as width so the controls below it are still
       on screen in landscape. */
    width: min(100%, 60vh);
    height: auto;
    aspect-ratio: 1;
  }
  .play.phone .hz {
    font-size: 54px;
  }
  .play.phone .band {
    font-size: 11px;
  }
  .play.phone .elapsed {
    font-size: 14px;
  }
  .play.phone h1 {
    font-size: 21px;
    text-align: center;
  }
  .play.phone .desc {
    font-size: 13.5px;
    max-width: 34ch;
  }
  .play.phone .controls {
    /* Play takes the full width on its own row; Stop and the level sit
       beneath it, where a misplaced thumb cannot hit them instead. */
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 10px;
    width: 100%;
    margin-top: 16px;
  }
  .play.phone .controls button {
    min-height: 44px;
    font-size: 15px;
  }
  /* .controls button out-specifies a bare .big, so Play would otherwise keep
     the 44px minimum meant for the secondary controls. */
  .play.phone .controls .big {
    grid-column: 1 / -1;
    min-height: 56px;
    font-size: 17px;
  }
  .play.phone .gain {
    width: 110px;
  }
  .play.phone .scrub {
    width: 100%;
    height: 44px;
    margin-top: 10px;
  }
  .play.phone .left {
    font-size: 12.5px;
  }
  .play.phone .gain :global(.entry),
  .play.phone .gain :global(.scrub) {
    /* 16px or iOS zooms the page when the field takes focus, and never
       zooms back out -- leaving the fixed tab bar half off-screen. */
    font-size: 16px;
    min-height: 44px;
  }

  /* ---- Phone, landscape ----------------------------------------------------
     About 295pt of usable height between the header and the tab bar. A ring
     plus a title plus two rows of controls plus the scrubber does not fit in
     that as a column at any ring size worth having, so the ring moves beside
     the controls instead of above them. Stacked, Pause ends up below the fold
     with nothing on screen to say it is there. */
  @media (max-height: 500px) {
    .play.phone {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      /* Explicit rows so the ring's `1 / -1` has a last line to reach. With
         only implicit rows, -1 resolves to line 2 and the ring spans one row,
         which silently turns this back into a column. Four covers the most
         the right-hand side ever holds (title, controls, scrubber, footnote);
         rows nothing lands in collapse to zero. */
      grid-template-rows: repeat(4, auto);
      /* "safe" matters: plain centring pushes overflow out of both ends, so
         on the shortest screens the top of the ring went up under the header
         where nothing could scroll it back. safe centres while it fits and
         falls back to start when it does not. */
      align-content: safe center;
      column-gap: 20px;
      padding: 6px 4px;
    }
    .play.phone .ring {
      grid-row: 1 / -1;
      align-self: center;
      /* 46vh, not 60: the usable height is not the viewport. The header and
         the tab bar together take about a third of a 428pt landscape screen,
         so 60vh overflowed and put Stop and the level below the fold. */
      width: min(38vw, 46vh);
    }
    .play.phone h1 {
      grid-column: 2;
      align-self: end;
      margin: 0;
      text-align: left;
    }
    .play.phone .desc {
      /* The description is the one thing here that can be read later. */
      display: none;
    }
    .play.phone .controls,
    .play.phone .scrub,
    .play.phone .left {
      grid-column: 2;
    }
    .play.phone .controls {
      margin-top: 10px;
    }
    .play.phone .hz {
      font-size: 40px;
    }
  }
</style>
