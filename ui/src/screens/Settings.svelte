<script lang="ts">
  import type { Settings, Theme } from "../lib/api";
  import ExamDate from "../lib/ExamDate.svelte";
  import { updateSettings } from "../lib/state.svelte";

  let { settings }: { settings: Settings } = $props();

  type PerDay = "wordsPerDay" | "charactersPerDay";
  function setPerDay(key: PerDay, input: HTMLInputElement) {
    const n = input.valueAsNumber;
    if (Number.isInteger(n) && n >= 1 && n <= 100) updateSettings({ [key]: n });
    else input.value = String(settings[key]);
  }

  const themes: [Theme, string][] = [
    ["system", "Same as the system"],
    ["light", "Light"],
    ["dark", "Dark"],
  ];
</script>

<h1>Settings</h1>

<section>
  <h2>Exam date</h2>
  <p class="soft">
    New words are spread over the days before it. The last three days are for reviews only, and
    the last two for characters.
  </p>
  <ExamDate date={settings.examDate} onchange={(examDate) => updateSettings({ examDate })} />
</section>

<section>
  <h2><label for="per-day">New words a day</label></h2>
  <p class="soft">Used when no exam is ahead.</p>
  <input
    id="per-day"
    type="number"
    min="1"
    max="100"
    value={settings.wordsPerDay}
    onchange={(e) => setPerDay("wordsPerDay", e.currentTarget)}
  />
</section>

<section>
  <h2><label for="characters-per-day">New characters to write a day</label></h2>
  <p class="soft">The most useful ones come first. Ten take about twelve minutes, plus reviews.</p>
  <input
    id="characters-per-day"
    type="number"
    min="1"
    max="100"
    value={settings.charactersPerDay}
    onchange={(e) => setPerDay("charactersPerDay", e.currentTarget)}
  />
</section>

<section>
  <h2>Pinyin</h2>
  <label>
    <input
      type="checkbox"
      checked={settings.showPinyin}
      onchange={(e) => updateSettings({ showPinyin: e.currentTarget.checked })}
    />
    Show pinyin in lessons
  </label>
</section>

<section>
  <h2><label for="theme">Colours</label></h2>
  <select
    id="theme"
    value={settings.theme}
    onchange={(e) => updateSettings({ theme: e.currentTarget.value as Theme })}
  >
    {#each themes as [value, label] (value)}
      <option {value}>{label}</option>
    {/each}
  </select>
</section>

<style>
  section {
    margin-top: 1.75rem;
  }
  section > :global(:last-child) {
    margin-top: 0.5rem;
  }
  label {
    display: inline-block;
  }
</style>
