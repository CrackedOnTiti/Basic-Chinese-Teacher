<!-- Three lists, because the Linux web view has no date picker. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { isoDate, longDate } from "./text";

  let { date, onchange }: { date: string | null; onchange: (date: string | null) => void } =
    $props();

  const now = new Date();
  const years = [now.getFullYear(), now.getFullYear() + 1, now.getFullYear() + 2];
  const months = Array.from({ length: 12 }, (_, i) =>
    new Date(2000, i, 1).toLocaleString("en-GB", { month: "long" }),
  );
  const [y, m, d] = untrack(() => date)?.split("-").map(Number) ?? [];
  let year = $state(y ?? now.getFullYear());
  let month = $state(m ?? now.getMonth() + 1);
  let day = $state(d ?? now.getDate());

  const picked = $derived(isoDate(year, month, day));
</script>

<div>
  <select bind:value={day} aria-label="Day">
    {#each { length: 31 } as _, i (i)}
      <option value={i + 1}>{i + 1}</option>
    {/each}
  </select>
  <select bind:value={month} aria-label="Month">
    {#each months as name, i (name)}
      <option value={i + 1}>{name}</option>
    {/each}
  </select>
  <select bind:value={year} aria-label="Year">
    {#each years as value (value)}
      <option {value}>{value}</option>
    {/each}
  </select>
  <button class="main" disabled={!picked || picked === date} onclick={() => onchange(picked)}>
    Save date
  </button>
  {#if date}
    <button onclick={() => onchange(null)}>No exam</button>
  {/if}
</div>
<p role="status">
  {#if !picked}
    That day does not exist.
  {:else if date}
    Your exam is on {longDate(date)}.
  {:else}
    No exam date set.
  {/if}
</p>

<style>
  div {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 0.75rem;
  }
  button:disabled {
    opacity: 0.5;
  }
</style>
