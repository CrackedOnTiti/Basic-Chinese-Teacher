<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "./lib/api";
  import { app, attempt, go, type Screen } from "./lib/state.svelte";
  import Lesson from "./screens/Lesson.svelte";
  import Lessons from "./screens/Lessons.svelte";
  import Exams from "./screens/Exams.svelte";
  import Paper from "./screens/Paper.svelte";
  import Report from "./screens/Report.svelte";
  import Session from "./screens/Session.svelte";
  import Settings from "./screens/Settings.svelte";
  import Today from "./screens/Today.svelte";
  import Words from "./screens/Words.svelte";
  import Writing from "./screens/Writing.svelte";

  type Tab = { screen: Screen; label: string; also?: Screen["name"][] };
  const tabs: Tab[] = [
    { screen: { name: "today" }, label: "Today", also: ["session", "writing"] },
    { screen: { name: "lessons" }, label: "Lessons", also: ["lesson"] },
    { screen: { name: "words" }, label: "Words" },
    { screen: { name: "exams" }, label: "Exam", also: ["paper", "report"] },
    { screen: { name: "settings" }, label: "Settings" },
  ];

  const isCurrent = (tab: Tab) =>
    app.screen.name === tab.screen.name || tab.also?.includes(app.screen.name);

  onMount(async () => {
    app.settings = (await attempt(api.settings())) ?? null;
  });

  $effect(() => {
    const theme = app.settings?.theme ?? "system";
    if (theme === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = theme;
  });
</script>

<nav aria-label="Main">
  {#each tabs as tab (tab.label)}
    <button aria-current={isCurrent(tab) ? "page" : undefined} onclick={() => go(tab.screen)}>
      {tab.label}
    </button>
  {/each}
</nav>

<main>
  {#if app.error}
    <p class="error" role="alert">{app.error}</p>
  {/if}
  {#if app.settings}
    {#if app.screen.name === "today"}
      <Today />
    {:else if app.screen.name === "session"}
      <Session />
    {:else if app.screen.name === "writing"}
      <Writing />
    {:else if app.screen.name === "lessons"}
      <Lessons />
    {:else if app.screen.name === "lesson"}
      {#key app.screen.lesson}
        <Lesson {...app.screen} />
      {/key}
    {:else if app.screen.name === "exams"}
      <Exams />
    {:else if app.screen.name === "paper"}
      <Paper id={app.screen.id} />
    {:else if app.screen.name === "report"}
      <Report id={app.screen.id} />
    {:else if app.screen.name === "words"}
      <Words />
    {:else}
      <Settings settings={app.settings} />
    {/if}
  {/if}
</main>

<style>
  nav {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    gap: 1.75rem;
    padding: 0 2rem;
    background: var(--paper);
    border-bottom: 1px solid var(--grid);
  }
  nav button {
    border: 0;
    border-bottom: 3px solid transparent;
    border-radius: 0;
    padding: 0.8rem 0 0.6rem;
    color: var(--soft);
  }
  nav button:hover:not(:disabled) {
    background: none;
    color: var(--ink);
  }
  nav button[aria-current] {
    color: var(--ink);
    border-color: var(--red);
  }
  main {
    max-width: 60rem;
    margin: 0 auto;
    padding: 2rem 2rem 4rem;
  }
  .error {
    margin-bottom: 1.5rem;
    padding: 0.6rem 1rem;
    border-left: 3px solid var(--red);
    background: var(--wash);
  }
</style>
