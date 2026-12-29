<!-- The correct character, drawn stroke by stroke. Click it to see it again. -->
<script lang="ts">
  import type { Glyph } from "./api";
  import { SIDE, glyphTransform, path, type Tone } from "./drawing";

  let {
    glyph,
    tones = [],
    numbers = false,
    animate = false,
  }: { glyph: Glyph; tones?: Tone[]; numbers?: boolean; animate?: boolean } = $props();

  const id = $props.id();
  let run = $state(0);
  const playing = $derived(animate || run > 0);
  // Units a second, with a short pause between strokes.
  const SPEED = 1300;
  const PAUSE = 0.18;

  const length = (m: Glyph["medians"][number]) =>
    m.slice(1).reduce((sum, p, i) => sum + Math.hypot(p[0] - m[i]![0], p[1] - m[i]![1]), 0);
  const timing = $derived.by(() => {
    let at = 0.3;
    return glyph.medians.map((m) => {
      // The wide brush starts a little before and ends a little after the middle line.
      const size = length(m) + 200;
      const time = size / SPEED;
      const start = at;
      at += time + PAUSE;
      return { size, time, start };
    });
  });
</script>

<button onclick={() => run++} aria-label="{glyph.char}, show the stroke order again">
  <svg viewBox="0 0 {SIDE} {SIDE}" aria-hidden="true">
    <path class="guide" d="M{SIDE / 2} 0V{SIDE}M0 {SIDE / 2}H{SIDE}" />
    <g transform={glyphTransform}>
      {#key run}
        {#each glyph.strokes as d, i (i)}
          {@render stroke(d, i)}
        {/each}
      {/key}
    </g>
    {#if numbers}
      {#each glyph.medians as m, i (i)}
        <text x={m[0]?.[0]} y={900 - (m[0]?.[1] ?? 0)} class={tones[i]}>{i + 1}</text>
      {/each}
    {/if}
  </svg>
</button>

{#snippet stroke(d: string, i: number)}
  <path {d} class={["shape", tones[i], { waiting: playing }]} />
  {#if playing}
    <clipPath id="{id}-{i}"><path {d} /></clipPath>
    <path
      d={path(glyph.medians[i] ?? [])}
      class={["brush", tones[i]]}
      clip-path="url(#{id}-{i})"
      style:--size={timing[i]?.size}
      style:animation-duration="{timing[i]?.time}s"
      style:animation-delay="{timing[i]?.start}s"
    />
  {/if}
{/snippet}

<style>
  button {
    display: block;
    width: 100%;
    padding: 0;
    border: 2px solid var(--grid);
    border-radius: 0;
  }
  button:hover:not(:disabled) {
    background: none;
  }
  svg {
    display: block;
    width: 100%;
    aspect-ratio: 1;
  }
  .guide {
    stroke: var(--rule);
    stroke-width: 3;
    stroke-dasharray: 18 14;
  }
  .shape {
    fill: var(--ink);
  }
  .shape.bad {
    fill: var(--red);
  }
  .shape.note {
    fill: var(--note);
  }
  .shape.waiting {
    fill: var(--rule);
  }
  .brush {
    fill: none;
    stroke: var(--ink);
    stroke-width: 200;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: var(--size) 3000;
    stroke-dashoffset: calc(var(--size) + 100);
    animation: draw linear forwards;
  }
  .brush.bad {
    stroke: var(--red);
  }
  .brush.note {
    stroke: var(--note);
  }
  @keyframes draw {
    to {
      stroke-dashoffset: 0;
    }
  }
  text {
    font-size: 64px;
    font-weight: 700;
    fill: var(--soft);
    stroke: var(--paper);
    stroke-width: 14;
    paint-order: stroke;
    text-anchor: middle;
  }
  text.bad {
    fill: var(--red);
  }
  text.note {
    fill: var(--note);
  }
</style>
