<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Daily, type ExamSummary, type LessonSummary, type Overview } from "../lib/api";
  import { EXAM_TIME, clock } from "../lib/exam";
  import Grid from "../lib/Grid.svelte";
  import { attempt, go, type Screen } from "../lib/state.svelte";
  import { longDate, plural } from "../lib/text";

  let o = $state<Overview>();
  let mock = $state<ExamSummary>();
  onMount(async () => {
    o = await attempt(api.overview());
    mock = (await attempt(api.examHome()))?.open.find((e) => e.kind.kind === "mock");
  });

  type Work = { title: string; screen: Screen; daily: Daily; done: string };
  const work = $derived<Work[]>(
    o
      ? [
          {
            title: "Words",
            screen: { name: "session" },
            daily: o.words,
            done: "All words are done for today.",
          },
          {
            title: "Writing",
            screen: { name: "writing" },
            daily: o.writing,
            done: "All characters are done for today.",
          },
        ]
      : [],
  );
  const maps = $derived(
    o
      ? [
          { one: "word", daily: o.words, how: "It fills up as you remember it longer." },
          { one: "character", daily: o.writing, how: "It fills up as you write it from memory." },
        ]
      : [],
  );
  const solid = (daily: Daily, one: string) =>
    `${daily.solid} of ${plural(daily.levels.length, one)} are solid`;
  const summary = ({ reviews, new: fresh }: Daily) =>
    [reviews && `${reviews} to review`, fresh && `${fresh} new`].filter(Boolean).join(", ");
  // The next word of the course, as the picture of the day.
  const picture = $derived(o?.words.levels.find(([, level]) => level === null)?.[0] ?? "好");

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

      <ul class="work">
        {#each work as { title, screen, daily, done } (title)}
          <li>
            {#if daily.reviews + daily.new > 0}
              <button class="main" onclick={() => go(screen)}>{title}</button>
              <span>{summary(daily)}</span>
              <span class="soft">about {plural(daily.minutes, "minute")}</span>
            {:else}
              <span class="soft">{done}</span>
            {/if}
          </li>
        {/each}
      </ul>

      {#if mock}
        <p class="lesson">
          <span class="soft">Mock exam not finished</span>
          <button class="link" onclick={() => mock && go({ name: "paper", id: mock.id })}>
            Go on, {clock(EXAM_TIME - mock.seconds)} left
          </button>
        </p>
      {/if}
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

  {#each maps as { one, daily, how } (one)}
    <section>
      <h2>{solid(daily, one)}</h2>
      <p class="soft">
        One square for each {one}. {how}
        {#if one === "character" && o.charactersByExam !== null}
          At this pace you will have started {o.charactersByExam} by the exam.
        {/if}
      </p>
      <div class="map" role="img" aria-label={solid(daily, one)}>
        {#each daily.levels as [item, level] (item)}
          <span title={item} style:--fill="{level === null ? 0 : 12 + level * 17.6}%"></span>
        {/each}
      </div>
    </section>
  {/each}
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
  .work {
    display: grid;
    gap: 0.75rem;
    margin: 1.5rem 0;
  }
  .work li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.4rem 1rem;
  }
  .work button {
    min-width: 7rem;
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
