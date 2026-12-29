<script lang="ts">
  import { onMount } from "svelte";
  import { api, type ExamKind, type ExamSummary, type Section } from "../lib/api";
  import { EXAM_TIME, clock, sections } from "../lib/exam";
  import { attempt, go } from "../lib/state.svelte";
  import { longDate, plural } from "../lib/text";

  let home = $state<{ open: ExamSummary[]; mocks: ExamSummary[] }>();
  let asking = $state(false);
  const load = async () => (home = await attempt(api.examHome()));
  onMount(load);

  const mock = $derived(home?.open.find((e) => e.kind.kind === "mock"));
  const isOpen = (section: Section) =>
    home?.open.some((e) => e.kind.kind === "practice" && e.kind.section === section);

  async function start(kind: ExamKind) {
    const id = await attempt(api.startExam(kind));
    if (id !== undefined) go({ name: "paper", id });
  }
  async function discard(id: number) {
    await attempt(api.discardExam(id));
    asking = false;
    await load();
  }
  const names = Object.entries(sections) as [Section, (typeof sections)[Section]][];
</script>

{#if home}
  <h1>Mock exam</h1>
  <p class="soft">
    Six sections, 100 points, two hours. You can close the app and go on later: the clock waits.
  </p>
  <div class="actions">
    {#if mock}
      <button class="main" onclick={() => start({ kind: "mock" })}>Go on with your mock</button>
      <span>{clock(EXAM_TIME - mock.seconds)} left</span>
      {#if asking}
        <button onclick={() => discard(mock.id)}>Throw it away</button>
        <button onclick={() => (asking = false)}>Keep it</button>
      {:else}
        <button class="link" onclick={() => (asking = true)}>Start over</button>
      {/if}
    {:else}
      <button class="main" onclick={() => start({ kind: "mock" })}>Start a mock exam</button>
    {/if}
  </div>

  {#if home.mocks.length}
    <h2>Your mocks</h2>
    <ul>
      {#each home.mocks as m (m.id)}
        <li>
          <strong>{m.points} of 100</strong>
          <span class="soft">
            {longDate(m.day)}, in {plural(Math.max(1, Math.round(m.seconds / 60)), "minute")}
          </span>
          <button class="link" onclick={() => go({ name: "report", id: m.id })}>
            Results
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  <h2>Practise one section</h2>
  <p class="soft">No clock. Questions you got wrong come back first.</p>
  <ul>
    {#each names as [section, { title, size }] (section)}
      <li>
        <strong>{title}</strong>
        <span class="soft">{size}{section === "lookalikes" ? ", not in the mock" : ""}</span>
        <button
          aria-label="{isOpen(section) ? 'Go on with' : 'Practise'} {title}"
          onclick={() => start({ kind: "practice", section })}
        >
          {isOpen(section) ? "Go on" : "Practise"}
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
    margin: 1rem 0 2.5rem;
  }
  h2 {
    margin-top: 2.5rem;
  }
  ul {
    margin-top: 0.75rem;
    border-top: 1px solid var(--grid);
  }
  li {
    display: grid;
    grid-template-columns: 12rem 1fr auto;
    align-items: center;
    gap: 1rem;
    padding: 0.6rem 0;
    border-bottom: 1px solid var(--rule);
  }
</style>
