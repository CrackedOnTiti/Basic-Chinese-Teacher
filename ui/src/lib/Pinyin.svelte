<!-- A line of Chinese with its pinyin above. Hidden pinyin keeps its place, so nothing jumps. -->
<script lang="ts">
  import { app } from "./state.svelte";
  import { syllables } from "./text";

  let { zh, py, always = false }: { zh: string; py: string; always?: boolean } = $props();
  const shown = $derived(always || (app.settings?.showPinyin ?? true));
</script>

<span class="line" lang="zh-Hans">
  {#each syllables(zh, py) as s, i (i)}
    <span class="syllable">
      <span class={["py", { hidden: !shown }]} lang="zh-Latn">{s.py}</span>
      <span class="zh">{s.zh}</span>
      {#if s.mark}<span class="zh mark">{s.mark}</span>{/if}
    </span>
  {/each}
</span>

<style>
  .line {
    display: inline-flex;
    flex-wrap: wrap;
    column-gap: 0.3rem;
  }
  .syllable {
    display: inline-grid;
    justify-items: center;
  }
  .py {
    grid-area: 1 / 1;
    min-height: 1.3em;
    font-size: 0.8rem;
    line-height: 1.3;
    color: var(--red);
  }
  .hidden {
    visibility: hidden;
  }
  .zh {
    grid-area: 2 / 1;
    font-size: 1.6rem;
    line-height: 1.25;
  }
  .mark {
    grid-area: 2 / 2;
  }
</style>
