<!-- One question that went wrong, or that got the points with a warning. -->
<script lang="ts">
  import type { Marked, Section } from "./api";
  import Prompt from "./Prompt.svelte";
  import { go } from "./state.svelte";
  import { hasHan } from "./text";

  let {
    marked: m,
    section,
    report,
  }: { marked: Marked; section: Section; report: number } = $props();

  // In the ordering section, the prompt is only the mark that ends the sentence.
  const end = $derived(section === "order" ? m.prompt : "");
  const lesson = () =>
    go({ name: "lesson", lesson: m.link.lesson, point: m.link.point, report });
</script>

<li>
  {#if section !== "order"}
    <p class={{ prompt: true, zh: hasHan(m.prompt) }}>
      <Prompt prompt={m.prompt} />
      {#if m.hint}<span class="py">{m.hint}</span>{/if}
    </p>
  {/if}
  <dl>
    <dt>You</dt>
    <dd class={{ zh: hasHan(m.given), wrong: m.outcome === "wrong" }}>
      {m.given || "No answer"}{m.given && end}
    </dd>
    <dt>{m.outcome === "accepted" ? "Best" : "Correct"}</dt>
    <dd class={{ zh: hasHan(m.correct), good: true }}>{m.correct}{end}</dd>
  </dl>
  {#if m.outcome === "accepted"}
    <p class="warning">
      You got the points, but your teacher may expect {m.correct}. {m.why}
    </p>
  {:else if m.why}
    <p>{m.why}</p>
  {/if}
  {#if m.meaning && section !== "lookalikes"}
    <p><span class="py">{m.pinyin}</span> {m.meaning}</p>
  {/if}
  <button class="link" onclick={lesson}>Lesson {m.link.lesson}: {m.link.name}</button>
</li>

<style>
  li {
    padding: 1rem 0;
    border-bottom: 1px solid var(--rule);
  }
  dl {
    display: grid;
    grid-template-columns: 4.5rem 1fr;
    align-items: baseline;
    margin: 0.4rem 0;
  }
  dt {
    color: var(--soft);
  }
  dd {
    margin: 0;
  }
  .zh {
    font-size: 1.4rem;
    line-height: 1.4;
  }
  .py {
    color: var(--red);
  }
  .prompt .py {
    font-size: 1.1rem;
  }
  .wrong {
    text-decoration: line-through;
    text-decoration-color: var(--red);
  }
  .good {
    color: var(--good);
  }
  .warning {
    padding-left: 0.75rem;
    border-left: 3px solid var(--note);
    color: var(--note);
  }
</style>
