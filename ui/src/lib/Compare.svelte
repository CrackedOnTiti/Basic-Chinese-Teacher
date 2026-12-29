<!-- What the learner wrote next to the correct character, with the strokes that went wrong. -->
<script lang="ts">
  import type { Drawing, Square } from "./api";
  import { SIDE, modelTones, path, remarks, tone } from "./drawing";
  import StrokeOrder from "./StrokeOrder.svelte";

  let { square, drawing }: { square: Square; drawing: Drawing } = $props();

  const toneOf = (i: number) => {
    const mark = square.verdict.marks[i];
    return mark && tone(mark);
  };
  const said = $derived(remarks(square, drawing));
</script>

<figure>
  <div class="pair">
    <div>
      <svg viewBox="0 0 {SIDE} {SIDE}" role="img" aria-label="Your {square.glyph.char}">
        <path class="guide" d="M{SIDE / 2} 0V{SIDE}M0 {SIDE / 2}H{SIDE}" />
        {#each drawing as points, i (i)}
          {@render line(path(points), i)}
        {/each}
      </svg>
      <span class="soft">Yours</span>
    </div>
    <div>
      <StrokeOrder glyph={square.glyph} tones={modelTones(square)} numbers />
      <span class="soft">Correct</span>
    </div>
  </div>
  <figcaption>
    {#each said as remark (remark)}<p>{remark}</p>{/each}
  </figcaption>
</figure>

{#snippet line(d: string, i: number)}
  <path {d} class={["ink", toneOf(i)]} />
{/snippet}

<style>
  figure {
    margin: 0;
  }
  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 1rem;
    text-align: center;
  }
  svg {
    display: block;
    width: 100%;
    aspect-ratio: 1;
    border: 2px solid var(--grid);
  }
  .guide {
    stroke: var(--rule);
    stroke-width: 3;
    stroke-dasharray: 18 14;
  }
  .ink {
    fill: none;
    stroke: var(--ink);
    stroke-width: 34;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .ink.bad {
    stroke: var(--red);
  }
  .ink.note {
    stroke: var(--note);
  }
</style>
