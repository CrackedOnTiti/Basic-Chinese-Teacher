<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Checked, type Drawing, type Point, type WritingCard } from "../lib/api";
  import Compare from "../lib/Compare.svelte";
  import DrawSquare from "../lib/DrawSquare.svelte";
  import Grid from "../lib/Grid.svelte";
  import StrokeOrder from "../lib/StrokeOrder.svelte";
  import { attempt, go } from "../lib/state.svelte";
  import { plural } from "../lib/text";

  let card = $state<WritingCard | null>();
  let drawings = $state<Drawing[]>([]);
  /** The square of each line, in the order they were written, for undo. */
  let history = $state<number[]>([]);
  let checked = $state<Checked>();
  let gaveUp = $state(false);
  let count = $state(0);
  let busy = false;

  onMount(() => step(api.startWriting()));

  async function step(next: Promise<WritingCard | null>) {
    const result = await attempt(next);
    if (result === undefined) return;
    card = result;
    count += 1;
    checked = undefined;
    gaveUp = false;
    clear();
  }

  /** One action at a time, so a double press never answers the next card. */
  async function once(action: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    await action();
    busy = false;
  }

  function add(square: number, line: Point[]) {
    drawings[square]?.push(line);
    history.push(square);
  }
  function undo() {
    const square = history.pop();
    if (square !== undefined) drawings[square]?.pop();
  }
  function clear() {
    drawings = Array.from({ length: card?.squares ?? 0 }, () => []);
    history = [];
  }

  const check = () =>
    once(async () => {
      if (history.length && !checked) checked = await attempt(api.grade(drawings));
    });
  const giveUp = () =>
    once(async () => {
      clear();
      gaveUp = true;
      checked = await attempt(api.grade(drawings));
    });
  const record = (right: boolean) => once(() => step(api.record(right).then(api.nextCharacter)));
  const claim = () => once(() => step(api.claim().then(api.nextCharacter)));

  function onkeydown(e: KeyboardEvent) {
    if (e.repeat || e.altKey || !card || checked) return;
    const z = e.key.toLowerCase() === "z";
    if (e.key === "Backspace" || z) undo();
    else if (e.ctrlKey || e.metaKey) return;
    else if (e.key === "Enter" && !(e.target instanceof HTMLButtonElement)) check();
  }

  /** Takes the focus, so Enter works right away and screen readers read on. */
  function focus(node: HTMLElement) {
    node.focus();
  }
  /** A click keeps the focus where it was, so Enter still checks the character. */
  function keepFocus(e: PointerEvent) {
    e.preventDefault();
  }

  // Every place of the character is hidden: 妈妈 must not give 妈 away.
  const cueText = $derived(card ? card.cue.word.replaceAll(card.char, "＿") : "");
  const alone = $derived(card ? [...card.cue.word].every((c) => c === card?.char) : true);
  const verdict = $derived.by(() => {
    if (!checked || !card) return "";
    if (card.step === "trace") return "Now remember it. You will write it without help in a moment.";
    if (checked.right) return "Right";
    return gaveUp
      ? "Trace it once more, then try again."
      : "Not quite. Trace it once more, then try again.";
  });
</script>

<svelte:window {onkeydown} />

{#if card === null}
  <div class="card">
    <Grid text="写" />
    <h1>Done for today</h1>
    <p class="soft">The characters come back when it is time to write them again.</p>
    <button class="main" {@attach focus} onclick={() => go({ name: "today" })}>Back to today</button>
  </div>
{:else if card}
  <p class="soft left">{plural(card.left, "character")} left</p>
  <div class="card">
    <div class="cue">
      {#if card.step === "trace"}
        <p class="soft">{card.new ? "New character: trace it" : "Trace it once more"}</p>
      {:else}
        <p class="soft">
          {card.step === "word" ? "Write the whole word from memory" : "Write it from memory"}
        </p>
      {/if}
      <p class="reading">
        {#if checked || card.step === "trace"}
          <span lang="zh-Hans">{card.cue.word}</span>
        {:else if card.step === "memory" && !alone}
          <span lang="zh-Hans">{cueText}</span>
        {/if}
        {card.cue.pinyin}
      </p>
      <p class="meaning">{card.cue.meaning}</p>
    </div>

    {#if checked}
      <div class="results">
        {#each checked.squares as square, i (i)}
          <div class="result"><Compare {square} drawing={drawings[i] ?? []} /></div>
        {/each}
      </div>
      <p role="status" class={{ good: checked.right && card.step !== "trace" }}>{verdict}</p>
      <div class="actions">
        <button class="main" {@attach focus} onclick={() => record(checked?.right ?? false)}>
          Continue
        </button>
        {#if card.step !== "trace" && !gaveUp}
          <button onclick={() => record(!checked?.right)}>
            {checked.right ? "Count it as wrong" : "Count it as right"}
          </button>
        {/if}
      </div>
    {:else}
      {#key count}
        <div class="squares" style:--count={drawings.length + (card.glyph ? 1 : 0)}>
          {#if card.glyph}
            <div class="square"><StrokeOrder glyph={card.glyph} animate numbers /></div>
          {/if}
          {#each drawings as drawing, i (i)}
            <div class="square">
              <DrawSquare
                {drawing}
                outline={card.glyph}
                label="Square {i + 1} of {drawings.length}, write here"
                online={(line) => add(i, line)}
              />
            </div>
          {/each}
        </div>
      {/key}
      <div class="actions">
        <button class="main" disabled={!history.length} onclick={check}>
          Check <kbd>Enter</kbd>
        </button>
        <button disabled={!history.length} onpointerdown={keepFocus} onclick={undo}>
          Undo <kbd>Z</kbd>
        </button>
        <button disabled={!history.length} onpointerdown={keepFocus} onclick={clear}>Clear</button>
      </div>
      {#if card.step !== "trace"}
        <button class="link" onclick={giveUp}>I don't remember</button>
      {:else if card.new}
        <button class="link" onclick={claim}>I can already write this</button>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .left {
    text-align: right;
    font-size: 0.9rem;
  }
  .card {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1rem;
    text-align: center;
  }
  .reading {
    font-size: 1.7rem;
    line-height: 1.3;
    color: var(--red);
  }
  .reading span {
    margin-right: 0.35em;
    color: var(--ink);
  }
  .meaning {
    font-size: 1.3rem;
  }
  .squares,
  .results {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 1.25rem;
    width: 100%;
  }
  .square {
    /* Large enough to write in, and the buttons stay in view. */
    --share: calc((100% - (var(--count) - 1) * 1.25rem) / var(--count));
    flex: 0 1 min(clamp(14rem, 52vh, 26rem), max(11rem, var(--share)));
  }
  .result {
    flex: 0 1 34rem;
  }
  .result:not(:only-child) {
    flex-basis: 26rem;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.75rem;
  }
  .actions button:disabled {
    opacity: 0.45;
  }
  kbd {
    font: inherit;
    font-size: 0.85rem;
    opacity: 0.65;
  }
  .good {
    color: var(--good);
  }
</style>
