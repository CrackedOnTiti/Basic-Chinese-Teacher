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
