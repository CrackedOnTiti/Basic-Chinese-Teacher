<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Card, type Example, type Feedback, type Mode } from "../lib/api";
  import Grid from "../lib/Grid.svelte";
  import { attempt, go } from "../lib/state.svelte";
  import { hasHan, plural } from "../lib/text";

  const prompts: Record<Mode, string> = {
    meaning: "What does it mean?",
    pinyin: "How do you say it?",
    fromPinyin: "Which word is it?",
    fromMeaning: "How do you write it?",
  };

  let card = $state<Card | null>();
  let feedback = $state<Feedback>();
  let picked = $state<string | null>(null);
  let busy = false;

  onMount(() => step(api.startSession()));

  async function step(next: Promise<Card | null>) {
    const result = await attempt(next);
    if (result === undefined) return;
    card = result;
    feedback = undefined;
    picked = null;
  }

  /** One action at a time, so a double press never answers the next card. */
  async function once(action: () => Promise<unknown>) {
    if (busy) return;
    busy = true;
    await action();
    busy = false;
  }

  const next = () => once(() => step(api.nextCard()));
  const learn = () =>
    once(async () => {
      if (card) await step(api.learn(card.word.hanzi).then(api.nextCard));
    });
  const know = () =>
    once(async () => {
      if (card) await step(api.know(card.word.hanzi).then(api.nextCard));
    });
  /** `choice` is null for "I don't know". */
  const answer = (choice: string | null) =>
    once(async () => {
      if (!card || feedback) return;
      picked = choice;
      feedback = await attempt(api.answer(card.word.hanzi, choice));
    });

  function onkeydown(e: KeyboardEvent) {
    if (e.repeat || e.ctrlKey || e.altKey || e.metaKey || !card) return;
    const onButton = e.target instanceof HTMLButtonElement;
    if (e.key === "Enter" && !onButton) {
      if (card.kind === "new") learn();
      else if (feedback) next();
    } else if (card.kind === "new" && e.key === "k") {
      know();
    } else if (card.kind === "question" && !feedback) {
      const choice = card.choices[Number(e.key) - 1];
      if (choice) answer(choice.hanzi);
      else if (e.key === "0") answer(null);
    }
  }

  /** Takes the focus, so Enter works right away and screen readers read on. */
  function focus(node: HTMLElement) {
    node.focus();
  }

  const size = (hanzi: string) => (hanzi.length > 3 ? "7rem" : "9rem");
</script>

<svelte:window {onkeydown} />

{#snippet sentence(example: Example | null)}
  {#if example}
    <div class="example">
      <p class="zh" lang="zh-Hans">{example.zh}</p>
      <p class="py">{example.pinyin}</p>
      <p class="soft">{example.en}</p>
    </div>
  {/if}
{/snippet}

{#if card === null}
  <div class="card">
    <Grid text="好" />
    <h1>Done for today</h1>
    <p class="soft">The words come back when it is time to see them again.</p>
    <button class="main" {@attach focus} onclick={() => go({ name: "today" })}>Back to today</button>
  </div>
{:else if card}
  <p class="soft left">{plural(card.left, "card")} left</p>
  <div class="card">
    {#if card.kind === "new"}
      <p class="soft">New word</p>
      <Grid text={card.word.hanzi} size={size(card.word.hanzi)} />
      <p class="reading">{card.word.pinyin}</p>
      <p class="meaning">{card.word.meaning}</p>
      {@render sentence(card.example)}
      <div class="actions">
        {#key card.word.hanzi}
          <button class="main" {@attach focus} onclick={learn}>Got it</button>
        {/key}
        <button onclick={know}>I already know this <kbd>K</kbd></button>
      </div>
    {:else}
      <p class="soft">{prompts[card.mode]}</p>
      <div class="prompt">
        {#if feedback || card.mode === "meaning" || card.mode === "pinyin"}
          <Grid text={card.word.hanzi} size={size(card.word.hanzi)} />
        {/if}
        {#if feedback || card.mode === "fromPinyin"}
          <p class="reading">{card.word.pinyin}</p>
        {/if}
        {#if feedback || card.mode === "pinyin" || card.mode === "fromMeaning"}
          <p class="meaning">{card.word.meaning}</p>
        {/if}
      </div>
      <ol class="choices">
        {#each card.choices as choice, i (choice.hanzi)}
          <li>
            <button
              class={{
                han: hasHan(choice.label),
                right: feedback && choice.hanzi === card.word.hanzi,
                wrong: feedback && !feedback.right && choice.hanzi === picked,
              }}
              disabled={!!feedback}
              onclick={() => answer(choice.hanzi)}
            >
              <kbd>{i + 1}</kbd>
              {choice.label}
            </button>
          </li>
        {/each}
      </ol>
      {#if feedback}
        <p role="status" class={{ good: feedback.right }}>
          {feedback.right ? "Right" : "Not quite. You will see it again in a moment."}
        </p>
        {@render sentence(feedback.example)}
        <button class="main" {@attach focus} onclick={next}>Continue</button>
      {:else}
        <button class="link" onclick={() => answer(null)}>
          I don't know <kbd>0</kbd>
        </button>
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
  .prompt {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
    min-height: 9.5rem;
  }
  .reading {
    font-size: 1.7rem;
    line-height: 1.3;
    color: var(--red);
  }
  .meaning {
    font-size: 1.3rem;
  }
  .example {
    padding-top: 0.75rem;
    border-top: 1px solid var(--rule);
    min-width: min(24rem, 100%);
  }
  .example .zh {
    font-size: 1.5rem;
  }
  .example .py {
    color: var(--red);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.75rem;
  }
  .choices {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.6rem;
    width: min(36rem, 100%);
  }
  .choices button {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    width: 100%;
    height: 100%;
    min-height: 3.5rem;
    text-align: left;
  }
  .choices .han {
    font-size: 1.6rem;
    line-height: 1.2;
  }
  .choices .right {
    border-color: var(--good);
    background: var(--good-wash);
    color: var(--good);
  }
  .choices .wrong {
    border-color: var(--red);
    background: var(--wash);
    text-decoration: line-through;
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
