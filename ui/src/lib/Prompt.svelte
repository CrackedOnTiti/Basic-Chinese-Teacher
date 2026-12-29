<!-- A sentence with its blanks, empty or filled in. -->
<script lang="ts">
  import { fillBlanks } from "./exam";

  let { prompt, choice = null }: { prompt: string; choice?: string | null } = $props();
</script>

{#each fillBlanks(prompt, choice) as { text, fill }, i (i)}{text}{#if fill !== undefined}<span
      class="blank">{fill || "\u00a0"}</span
    >{/if}{/each}

<style>
  .blank {
    display: inline-block;
    min-width: 2.2em;
    margin: 0 0.15em;
    border-bottom: 2px solid var(--grid);
    color: var(--red);
    text-align: center;
  }
</style>
