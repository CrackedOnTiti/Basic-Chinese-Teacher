<!-- Questions with their own options, after a text in the reading section. -->
<script lang="ts">
  import type { ExamPart, OnAnswer } from "./api";
  import Pinyin from "./Pinyin.svelte";
  import Prompt from "./Prompt.svelte";
  import { hasHan } from "./text";

  let { part, onanswer }: { part: ExamPart; onanswer: OnAnswer } = $props();

  function pick(question: number, option: string) {
    onanswer(question, (a) => (a.choice = a.choice === option ? null : option));
  }
</script>

{#if part.passage}
  <div class="text"><Pinyin zh={part.passage.zh} py={part.passage.py} always /></div>
{/if}

<ol>
  {#each part.questions as q, i (i)}
    <li>
      <p class={{ zh: hasHan(q.prompt) }}>
        <span class="soft">{i + 1}</span>
        <Prompt prompt={q.prompt} choice={part.answers[i]?.choice} />
        {#if q.hint}<span class="py">{q.hint}</span>{/if}
      </p>
      <div class="options">
        {#each q.options as option (option)}
          <button
            class={{ han: hasHan(option), picked: part.answers[i]?.choice === option }}
            aria-pressed={part.answers[i]?.choice === option}
            onclick={() => pick(i, option)}
          >
            {option}
          </button>
        {/each}
      </div>
    </li>
  {/each}
</ol>

<style>
  .text {
    margin-bottom: 1.5rem;
    padding: 1rem 1.25rem;
    background: var(--wash);
  }
  li {
    padding: 0.9rem 0;
    border-bottom: 1px solid var(--rule);
  }
  .soft {
    margin-right: 0.6rem;
    font-size: 1rem;
  }
  .zh {
    font-size: 1.5rem;
    line-height: 1.4;
  }
  .py {
    margin-left: 0.6rem;
    color: var(--red);
  }
  .options {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6rem;
    margin-top: 0.6rem;
  }
  .han {
    font-size: 1.3rem;
    line-height: 1.3;
  }
  .picked {
    border-color: var(--red);
    background: var(--red);
    color: var(--red-ink);
  }
  .picked:hover:not(:disabled) {
    background: var(--red);
  }
</style>
