<script lang="ts">
  import { onMount, tick } from "svelte";
  import { api, type Lesson } from "../lib/api";
  import Pinyin from "../lib/Pinyin.svelte";
  import PointCheck from "../lib/PointCheck.svelte";
  import { app, attempt, go, updateSettings } from "../lib/state.svelte";

  let {
    lesson,
    point: wanted = null,
    report,
  }: { lesson: number; point?: string | null; report?: number } = $props();

  let l = $state<Lesson>();
  onMount(async () => {
    l = await attempt(api.lesson(lesson));
    await tick();
    if (wanted) document.getElementById(wanted)?.scrollIntoView();
  });

  function openLesson(next: number | null | undefined) {
    if (next != null) go({ name: "lesson", lesson: next });
  }
</script>

{#if l}
  <header>
    <div>
      {#if report !== undefined}
        <button class="link" onclick={() => go({ name: "report", id: report })}>
          Back to the results
        </button>
      {:else}
        <button class="link" onclick={() => go({ name: "lessons" })}>All lessons</button>
      {/if}
      <h1>{l.lesson}. {l.title} <span class="zh" lang="zh-Hans">{l.titleZh}</span></h1>
      <p class="soft">{l.goal}</p>
    </div>
    <label>
      <input
        type="checkbox"
        checked={app.settings?.showPinyin}
        onchange={(e) => updateSettings({ showPinyin: e.currentTarget.checked })}
      />
      Pinyin
    </label>
  </header>

  {#each l.points as point (point.id)}
    <section id={point.id} class={{ wanted: point.id === wanted }}>
      <h2>{point.name}</h2>
      <p>{point.explain}</p>
      <ul>
        {#each point.examples as line (line.zh)}
          <li>
            <Pinyin zh={line.zh} py={line.py} />
            <span class="soft">{line.en}</span>
          </li>
        {/each}
      </ul>
      <p class="mistake">
        <span class="soft">Common mistake</span>
        <s>{point.mistake.wrong}</s>
        <span>{point.mistake.right}</span>
        <span class="soft why">{point.mistake.why}</span>
      </p>
      <PointCheck {point} />
    </section>
  {/each}

  {#if l.dialogue.length}
    <section>
      <h2>Dialogue</h2>
      <ul>
        {#each l.dialogue as line, i (i)}
          <li class="said">
            <span class="who">{line.who}</span>
            <Pinyin zh={line.zh} py={line.py} />
            <span class="soft">{line.en}</span>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  {#if l.next !== null}
    <button class="main" onclick={() => openLesson(l?.next)}>
      Next lesson
    </button>
  {/if}
{/if}

<style>
  header {
    display: flex;
    justify-content: space-between;
    align-items: flex-end;
    gap: 1rem;
  }
  header label {
    white-space: nowrap;
  }
  .zh {
    font-weight: 400;
  }
  section {
    margin: 2rem 0;
    padding-top: 1.5rem;
    border-top: 1px solid var(--grid);
    /* Clear of the menu when it is scrolled to. */
    scroll-margin-top: 3rem;
  }
  .wanted h2 {
    color: var(--red);
  }
  h2 {
    margin-bottom: 0.4rem;
  }
  ul {
    margin: 1rem 0;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 1.5rem;
    align-items: end;
    padding: 0.4rem 0;
    border-bottom: 1px solid var(--rule);
  }
  .said {
    grid-template-columns: 1.5rem minmax(0, 1.4fr) minmax(0, 1fr);
    gap: 1rem;
  }
  .who {
    color: var(--red);
  }
  .mistake {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.25rem 1rem;
    font-size: 1.15rem;
  }
  .mistake .soft {
    font-size: 1rem;
  }
  .mistake s {
    text-decoration-color: var(--red);
    text-decoration-thickness: 2px;
  }
  .why {
    flex-basis: 100%;
  }
</style>
