<!-- Questions that share one list of answers: pick a question, then an answer from the list. -->
<script lang="ts">
  import type { ExamPart, OnAnswer } from "./api";
  import { nextBlank } from "./exam";
  import Prompt from "./Prompt.svelte";
  import { hasHan } from "./text";

  let { part, onanswer }: { part: ExamPart; onanswer: OnAnswer } = $props();

  let current = $derived(nextBlank(part, -1) ?? 0);

  function pick(option: string) {
    const question = current;
    // The same answer again takes it back.
    const choice = part.answers[question]?.choice === option ? null : option;
    onanswer(question, (a) => (a.choice = choice));
    current = choice === null ? question : (nextBlank(part, question) ?? question);
  }
  const used = $derived(new Set(part.answers.map((a) => a.choice)));
  // Measure words can come back, the others are used once.
  const once = $derived(part.section !== "measures");
</script>

<ol class={{ short: part.section !== "measures" }}>
  {#each part.questions as q, i (i)}
    <li>
      <button aria-pressed={i === current} onclick={() => (current = i)}>
        <span class="soft">{i + 1}</span>
        <span class="zh" lang="zh-Hans">
          {#if part.section === "pinyin"}
            {q.prompt}
          {:else}
            <Prompt prompt={q.prompt} choice={part.answers[i]?.choice} />
          {/if}
        </span>
        <span class="py">{q.hint || (part.section === "pinyin" ? part.answers[i]?.choice : "")}</span>
      </button>
    </li>
  {/each}
</ol>

<div class="bank" role="group" aria-label="Answers for question {current + 1}">
  {#each part.bank as option (option)}
    <button
      class={{
        han: hasHan(option),
        used: once && used.has(option),
        picked: part.answers[current]?.choice === option,
      }}
      onclick={() => pick(option)}
    >
      {option}
    </button>
  {/each}
</div>

<style>
  .short {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(17rem, 1fr));
    column-gap: 1.5rem;
  }
  li button {
    display: flex;
    align-items: baseline;
    gap: 0.9rem;
    width: 100%;
    min-height: 3.4rem;
    border: 0;
    border-bottom: 1px solid var(--rule);
    border-left: 3px solid transparent;
    border-radius: 0;
    text-align: left;
  }
  li button[aria-pressed="true"] {
    border-left-color: var(--red);
    background: var(--wash);
  }
  .zh {
    font-size: 1.5rem;
    line-height: 1.4;
  }
  .py {
    margin-left: auto;
    color: var(--red);
  }
  .bank {
    position: sticky;
    bottom: 0;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.5rem;
    margin-top: 1rem;
    padding: 0.9rem 0;
    background: var(--paper);
    border-top: 1px solid var(--grid);
  }
  .han {
    font-size: 1.5rem;
    line-height: 1.2;
  }
  .used {
    border-color: var(--rule);
    color: var(--soft);
  }
  .picked {
    border-color: var(--red);
    background: var(--wash);
  }
</style>
