<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Answer, type OnAnswer, type Paper } from "../lib/api";
  import BankPart from "../lib/BankPart.svelte";
  import ChoicePart from "../lib/ChoicePart.svelte";
  import { clock, filled, sections } from "../lib/exam";
  import OrderPart from "../lib/OrderPart.svelte";
  import { attempt, go } from "../lib/state.svelte";
  import { plural } from "../lib/text";

  let { id }: { id: number } = $props();

  let paper = $state<Paper>();
  let shown = $state(0);
  let left = $state<number | null>(null);
  let asking = $state(false);
  let finishing = false;
  /** Saves run one after the other, so an old answer never lands on a newer one. */
  let saving: Promise<unknown> = Promise.resolve();

  /** Seconds between two calls that store the time spent. */
  const COUNT_EVERY = 10;

  onMount(() => {
    let seconds = 0;
    const timer = setInterval(async () => {
      if (!paper || finishing) return;
      seconds += 1;
      if (left !== null) left -= 1;
      if (left !== null && left <= 0) return finish();
      if (seconds % COUNT_EVERY === 0) {
        const real = await attempt(api.countExamTime(id));
        if (real !== undefined) left = real;
      }
    }, 1000);
    open();
    return () => {
      clearInterval(timer);
      if (paper && !finishing) attempt(api.countExamTime(id));
    };
  });

  async function open() {
    const opened = await attempt(api.openExam(id));
    left = opened?.secondsLeft ?? null;
    paper = opened;
  }

  const onanswer: OnAnswer = (question, change) => {
    const part = shown;
    const answer = paper?.parts[part]?.answers[question];
    if (!answer || finishing) return;
    change(answer);
    const saved = $state.snapshot(answer) as Answer;
    saving = saving.then(() => attempt(api.saveExamAnswer(id, part, question, saved)));
  };

  async function finish() {
    if (finishing) return;
    finishing = true;
    await saving;
    const done = await attempt(api.finishExam(id).then(() => true));
    if (done) go({ name: "report", id });
    else finishing = false;
  }

  function show(part: number) {
    shown = part;
    asking = false;
    window.scrollTo(0, 0);
  }

  const part = $derived(paper?.parts[shown]);
  const blank = $derived(
    paper?.parts.reduce((sum, p) => sum + p.questions.length - filled(p), 0) ?? 0,
  );
  const last = $derived(shown === (paper?.parts.length ?? 1) - 1);
</script>

{#if paper && part}
  {#if left !== null}
    <div class="bar">
      <div class="tabs" role="group" aria-label="Sections">
        {#each paper.parts as p, i (p.section)}
          <button
            aria-current={i === shown ? "step" : undefined}
            aria-label="Section {i + 1}, {sections[p.section].title}, {filled(p)} of {p.questions
              .length} answered"
            onclick={() => show(i)}
          >
            {i + 1}
            <span class={{ soft: true, full: filled(p) === p.questions.length }}>
              {filled(p)}/{p.questions.length}
            </span>
          </button>
        {/each}
      </div>
      <span class={{ time: true, short: left < 600 }} role="timer">{clock(left)}</span>
    </div>
  {/if}

  <h1>{sections[part.section].title}</h1>
  <p class="soft task">{sections[part.section].task}</p>

  {#key part.section}
    {#if part.section === "order"}
      <OrderPart {part} {onanswer} />
    {:else if part.bank.length}
      <BankPart {part} {onanswer} />
    {:else}
      <ChoicePart {part} {onanswer} />
    {/if}
  {/key}

  <div class="actions">
    {#if asking}
      <p>{blank === 1 ? "One question has" : `${blank} questions have`} no full answer yet.</p>
      <button class="main" onclick={finish}>Finish anyway</button>
      <button onclick={() => (asking = false)}>Go on</button>
    {:else}
      {#if !last}
        <button class="main" onclick={() => show(shown + 1)}>Next section</button>
      {/if}
      <button class={{ main: last }} onclick={() => (blank ? (asking = true) : finish())}>
        {left === null ? "Check my answers" : "Finish the exam"}
      </button>
      {#if left !== null}
        <span class="soft">
          {blank ? `${plural(blank, "question")} left. ` : ""}You can close the app and go on later.
          The clock waits.
        </span>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .bar {
    position: sticky;
    top: 3.1rem;
    z-index: 1;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    margin: -1rem 0 1.5rem;
    padding: 0.6rem 0;
    background: var(--paper);
    border-bottom: 1px solid var(--rule);
  }
  .tabs {
    display: flex;
    gap: 0.4rem;
  }
  .tabs button {
    padding: 0.3rem 0.7rem;
    border-color: var(--rule);
  }
  .tabs button[aria-current] {
    border-color: var(--red);
    background: var(--wash);
  }
  .tabs span {
    font-size: 0.8rem;
  }
  .tabs .full {
    color: var(--good);
  }
  .time {
    font-size: 1.3rem;
    font-variant-numeric: tabular-nums;
  }
  .short {
    color: var(--red);
  }
  .task {
    margin: 0.25rem 0 1.25rem;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
    margin-top: 2rem;
  }
</style>
