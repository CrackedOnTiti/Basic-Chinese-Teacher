<!--
  A square to write in. Works with a mouse, a finger and a pen, and with a phone used as a pen
  tablet, which the system reports as one of these.
-->
<script lang="ts">
  import type { Drawing, Glyph, Point } from "./api";
  import { SIDE, glyphTransform, path, toSquare } from "./drawing";

  let {
    drawing,
    outline = null,
    label,
    online,
  }: {
    drawing: Drawing;
    outline?: Glyph | null;
    label: string;
    /** Called with each finished line. */
    online: (line: Point[]) => void;
  } = $props();

  let line = $state<Point[]>([]);
  let pointer: number | null = null;
  let lastSeen = 0;
  /** A pointer silent for this long was lost without a release, in milliseconds. */
  const LOST = 700;
  // Measured once for each line: the page can't move while writing.
  let box = new DOMRect();

  function down(e: PointerEvent & { currentTarget: SVGSVGElement }) {
    // Left button, finger or pen tip only.
    if (e.button !== 0) return;
    if (pointer !== null) {
      // A second finger or a resting palm, unless the first pointer was lost.
      if (e.timeStamp - lastSeen < LOST) return;
      finish();
    }
    lastSeen = e.timeStamp;
    e.preventDefault();
    pointer = e.pointerId;
    box = e.currentTarget.getBoundingClientRect();
    try {
      e.currentTarget.setPointerCapture(e.pointerId);
    } catch {
      // Without capture, lines that leave the square just end there.
    }
    line = [toSquare(e.clientX, e.clientY, box)];
  }

  function move(e: PointerEvent) {
    if (e.pointerId !== pointer) return;
    lastSeen = e.timeStamp;
    // A missed release, for example after a dialog took the mouse.
    if (e.pointerType === "mouse" && e.buttons === 0) return finish();
    // Fast strokes: the browser groups the positions between two frames in one event.
    const all = e.getCoalescedEvents?.() ?? [];
    for (const p of all.length ? all : [e]) add(toSquare(p.clientX, p.clientY, box));
  }

  function add(p: Point) {
    const last = line.at(-1);
    if (!last || Math.hypot(p[0] - last[0], p[1] - last[1]) >= 3) line.push(p);
  }

  function up(e: PointerEvent) {
    if (e.pointerId !== pointer) return;
    // The release can be far from the last move when writing fast.
    if (e.type === "pointerup") add(toSquare(e.clientX, e.clientY, box));
    finish();
  }

  function finish() {
    pointer = null;
    if (line.length) online($state.snapshot(line) as Point[]);
    line = [];
  }
</script>

<svg
  viewBox="0 0 {SIDE} {SIDE}"
  role="img"
  aria-label={label}
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
>
  <path class="guide" d="M{SIDE / 2} 0V{SIDE}M0 {SIDE / 2}H{SIDE}" />
  {#if outline}
    <g transform={glyphTransform} class="outline">
      {#each outline.strokes as d, i (i)}<path {d} />{/each}
    </g>
  {/if}
  <g class="ink">
    {#each drawing as points, i (i)}<path d={path(points)} />{/each}
    <path d={path(line)} />
  </g>
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    aspect-ratio: 1;
    border: 2px solid var(--grid);
    cursor: crosshair;
    /* Writing never scrolls, zooms or selects. */
    touch-action: none;
    user-select: none;
    -webkit-user-select: none;
  }
  .guide {
    stroke: var(--rule);
    stroke-width: 3;
    stroke-dasharray: 18 14;
  }
  .outline {
    fill: var(--rule);
  }
  .ink {
    fill: none;
    stroke: var(--ink);
    stroke-width: 34;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
