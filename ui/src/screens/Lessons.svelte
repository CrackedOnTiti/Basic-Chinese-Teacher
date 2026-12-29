<script lang="ts">
  import { onMount } from "svelte";
  import { api, type LessonSummary } from "../lib/api";
  import { attempt, go } from "../lib/state.svelte";

  let lessons = $state<LessonSummary[]>([]);
  onMount(async () => (lessons = (await attempt(api.lessons())) ?? []));
</script>

<h1>Lessons</h1>
<p class="soft">Read them in order or pick what you need. Words don't depend on them.</p>

<ul>
  {#each lessons as l (l.lesson)}
    <li>
      <button onclick={() => go({ name: "lesson", lesson: l.lesson })}>
        <span class="number">{l.lesson}</span>
        <span class="text">
          <span class="title">{l.title} <span class="zh" lang="zh-Hans">{l.titleZh}</span></span>
          <span class="soft">{l.goal}</span>
        </span>
        <span class={l.pointsRight === l.points ? "done" : "soft"}>
          {l.pointsRight === l.points ? "Done" : `${l.pointsRight} of ${l.points}`}
        </span>
      </button>
    </li>
  {/each}
</ul>

<style>
  ul {
    margin-top: 1.5rem;
    border-top: 1px solid var(--rule);
  }
  li button {
    display: flex;
    align-items: center;
    gap: 1.25rem;
    width: 100%;
    padding: 0.8rem 0.5rem;
    border: 0;
    border-bottom: 1px solid var(--rule);
    border-radius: 0;
    text-align: left;
  }
  .number {
    width: 2rem;
    font-size: 1.5rem;
    color: var(--red);
    text-align: center;
  }
  .text {
    flex: 1;
    display: flex;
    flex-direction: column;
  }
  .title {
    font-weight: 700;
  }
  .zh {
    margin-left: 0.4rem;
    font-size: 1.2rem;
    font-weight: 400;
  }
  .done {
    color: var(--good);
  }
</style>
