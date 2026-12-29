<script lang="ts">
  import { onMount } from "svelte";
  import { api, type LessonSummary, type Overview } from "../lib/api";
  import Grid from "../lib/Grid.svelte";
  import { attempt, go } from "../lib/state.svelte";
  import { longDate, plural } from "../lib/text";

  let o = $state<Overview>();
  onMount(async () => (o = await attempt(api.overview())));

  const todo = $derived(o ? o.reviews + o.newWords : 0);
  // The next word of the course, as the picture of the day.
  const picture = $derived(o?.words.find(([, level]) => level === null)?.[0] ?? "好");

  function openLesson(next: LessonSummary | null | undefined) {
    if (next) go({ name: "lesson", lesson: next.lesson });
  }
</script>

{#if o}
  <div class="top">
    <Grid text={[...picture][0] ?? "好"} size="15rem" />
    <div>
      {#if o.daysLeft === 0}
        <h1>Your exam is today</h1>
        <p>Good luck!</p>
      {:else if o.daysLeft !== null && o.examDate}
        <h1>{plural(o.daysLeft, "day")} until your exam</h1>
        <p class="soft">{longDate(o.examDate)}</p>
      {:else}
        <h1>Chinese practice</h1>
        <p>
          <button class="link" onclick={() => go({ name: "settings" })}>Set your exam date</button>
          to spread the words over the days you have.
        </p>
      {/if}

      <div class="words">
        {#if todo > 0}
          <p>
            {[
              o.reviews && `${plural(o.reviews, "word")} to review`,
              o.newWords && plural(o.newWords, "new word"),
            ]
              .filter(Boolean)
              .join(" and ")} today.
          </p>
          <button class="main" onclick={() => go({ name: "session" })}>Practise words</button>
        {:else}
          <p>All words are done for today.</p>
        {/if}
      </div>

      {#if o.nextLesson}
        <p class="lesson">
          <span class="soft">Next lesson</span>
          <button class="link" onclick={() => openLesson(o?.nextLesson)}>
            {o.nextLesson.lesson}. {o.nextLesson.title}
            {o.nextLesson.titleZh}
          </button>
        </p>
      {/if}
    </div>
  </div>

  <section>
    <h2>{o.solid} of {o.words.length} words are solid</h2>
    <p class="soft">One square for each word. It fills up as you remember it longer.</p>
    <div class="map" role="img" aria-label="{o.solid} of {o.words.length} words are solid">
      {#each o.words as [hanzi, level] (hanzi)}
        <span title={hanzi} style:--fill="{level === null ? 0 : 12 + level * 17.6}%"></span>
      {/each}
    </div>
  </section>
{/if}

<style>
  .top {
    display: flex;
    flex-wrap: wrap;
    gap: 2.5rem;
    align-items: center;
  }
  .top > div {
    flex: 1 1 20rem;
  }
  .words {
    margin: 1.5rem 0;
  }
  .words button {
    margin-top: 0.75rem;
  }
  .lesson {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.75rem;
  }
  section {
    margin-top: 3rem;
  }
  .map {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(1.5rem, 1fr));
    margin-top: 1rem;
    border-top: 1px solid var(--rule);
    border-left: 1px solid var(--rule);
  }
  .map span {
    aspect-ratio: 1;
    border-right: 1px solid var(--rule);
    border-bottom: 1px solid var(--rule);
    background: color-mix(in srgb, var(--red) var(--fill), var(--paper));
  }
</style>
