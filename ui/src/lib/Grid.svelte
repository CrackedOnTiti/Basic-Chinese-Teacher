<!-- Characters on practice paper, one square each. -->
<script lang="ts">
  let { text, size = "9rem" }: { text: string; size?: string } = $props();
</script>

<span class="row" lang="zh-Hans" style:--size={size}>
  {#each [...text] as char, i (i)}
    <span class="square">{char}</span>
  {/each}
</span>

<style>
  .row {
    display: inline-flex;
    border: 2px solid var(--grid);
  }
  .square {
    display: grid;
    place-items: center;
    width: var(--size);
    height: var(--size);
    font-size: calc(var(--size) * 0.78);
    line-height: 1;
    background:
      repeating-linear-gradient(var(--rule) 0 6px, transparent 6px 11px) center / 1px 100% no-repeat,
      repeating-linear-gradient(90deg, var(--rule) 0 6px, transparent 6px 11px) center / 100% 1px
        no-repeat;
  }
  .square + .square {
    border-left: 2px solid var(--grid);
  }
</style>
