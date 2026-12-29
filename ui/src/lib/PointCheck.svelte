<!-- The quick question at the end of a lesson point. It can be answered again after a mistake. -->
<script lang="ts">
  import { api, type LessonPoint } from "./api";
  import { attempt } from "./state.svelte";
  import { hasHan } from "./text";

  let { point }: { point: LessonPoint } = $props();

  let picked = $state<string>();
  let right = $state<boolean>();

  async function answer(option: string) {
    const result = await attempt(api.check(point.id, option));
    if (!result) return;
    picked = option;
    right = result.right;
  }
</script>

<div class="check">
  <p>
    {point.question}
    {#if right === undefined && point.right}
      <span class="good">Answered</span>
    {/if}
  </p>
  <div class="options">
    {#each point.options as option (option)}
      <button
        class={{
          han: hasHan(option),
          right: right && option === picked,
          wrong: right === false && option === picked,
        }}
        disabled={right}
        onclick={() => answer(option)}
      >
        {option}
      </button>
    {/each}
  </div>
  <p role="status" class={{ good: right }}>
    {#if right}Right{:else if right === false}Not quite. Look at the examples and try again.{/if}
  </p>
</div>

<style>
  .check {
    margin-top: 1.25rem;
    padding: 1rem 1.25rem;
    background: var(--wash);
  }
  .options {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    margin: 0.6rem 0;
  }
  .han {
    font-size: 1.25rem;
    line-height: 1.3;
  }
  .right {
    border-color: var(--good);
    background: var(--good-wash);
    color: var(--good);
  }
  .wrong {
    border-color: var(--red);
    text-decoration: line-through;
  }
  .good {
    color: var(--good);
  }
  [role="status"] {
    min-height: 1.5em;
  }
</style>
