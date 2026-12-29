<script lang="ts">
  import { api, type ListedWord } from "../lib/api";
  import { attempt } from "../lib/state.svelte";
  import { longDate, plural } from "../lib/text";

  let text = $state("");
  let words = $state<ListedWord[]>();
  let latest = 0;

  $effect(() => {
    const id = ++latest;
    attempt(api.words(text)).then((found) => {
      // A slow answer to an older search must not replace a newer one.
      if (found && id === latest) words = found;
    });
  });

  const status = (w: ListedWord) =>
    w.level === null ? "New" : w.level >= 3 ? "Solid" : "Learning";
</script>

<h1>Words</h1>
<input
  type="search"
  bind:value={text}
  placeholder="Characters, English or pinyin"
  aria-label="Search words"
/>

{#if words}
  <p class="soft" role="status">{plural(words.length, "word")}</p>
  {#if words.length}
    <table>
      <thead>
        <tr>
          <th>Word</th><th>Pinyin</th><th>Meaning</th><th>Lesson</th><th>Progress</th>
        </tr>
      </thead>
      <tbody>
        {#each words as w (w.hanzi)}
          <tr>
            <td class="zh" lang="zh-Hans">{w.hanzi}</td>
            <td class="py">{w.pinyin}</td>
            <td>{w.meaning}</td>
            <td>{w.lesson}</td>
            <td title={w.due ? `Next review ${longDate(w.due)}` : undefined}>{status(w)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p>Nothing matches. Pinyin works without tones, for example "tushuguan".</p>
  {/if}
{/if}

<style>
  input {
    width: min(24rem, 100%);
    margin: 1rem 0 0.75rem;
  }
  table {
    width: 100%;
    margin-top: 0.5rem;
    border-collapse: collapse;
  }
  th {
    font-weight: 400;
    color: var(--soft);
    text-align: left;
  }
  th,
  td {
    padding: 0.45rem 0.75rem 0.45rem 0;
    border-bottom: 1px solid var(--rule);
  }
  .zh {
    font-size: 1.5rem;
    line-height: 1.3;
    white-space: nowrap;
  }
  .py {
    color: var(--red);
  }
</style>
