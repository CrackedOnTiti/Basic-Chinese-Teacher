<!-- Words to put in order. The sentence can then be written by hand, one square a character. -->
<script lang="ts">
  import type { Answer, ExamPart, OnAnswer, Point } from "./api";
  import DrawSquare from "./DrawSquare.svelte";
  import { addLine, isFilled, toggleWord } from "./exam";

  let { part, onanswer }: { part: ExamPart; onanswer: OnAnswer } = $props();

  let writing = $state<number | null>(null);
  /** Word and character of each line, in the order they were written, for undo. */
  let history = $state<[word: number, char: number][]>([]);

  const items = $derived(
    part.questions.flatMap((q, i) => {
      const answer = part.answers[i];
      return answer ? [{ q, answer }] : [];
    }),
  );

  const move = (question: number, word: number) => onanswer(question, (a) => toggleWord(a, word));
  function write(question: number) {
    writing = writing === question ? null : question;
    history = [];
  }
  function draw(question: number, word: number, char: number, line: Point[]) {
    onanswer(question, (a) => addLine(a, word, char, line));
    history.push([word, char]);
  }
  function undo(question: number) {
    const [word, char] = history.pop() ?? [];
    if (word === undefined || char === undefined) return;
    onanswer(question, (a) => a.written[word]?.[char]?.pop());
  }
  function clear(question: number) {
    onanswer(question, (a) => (a.written = {}));
    history = [];
  }
  const isWritten = (answer: Answer) =>
    Object.values(answer.written).some((word) => word.some((drawing) => drawing.length));
</script>

<ol>
  {#each items as { q, answer }, i (i)}
    <li>
      <div class="line">
        <span class="soft">{i + 1}</span>
        <div class="sentence" lang="zh-Hans">
          {#each answer.order as word (word)}
            <button aria-label="Take back {q.options[word]}" onclick={() => move(i, word)}>
              {q.options[word]}
            </button>
          {/each}
          <span>{q.prompt}</span>
        </div>
      </div>
      <div class="words" lang="zh-Hans">
        {#each q.options as option, word (word)}
          <button
            disabled={answer.order.includes(word)}
            onclick={() => move(i, word)}>{option}</button
          >
        {/each}
      </div>
      {#if isFilled(part, i)}
        <button class="link" aria-expanded={writing === i} onclick={() => write(i)}>
          {#if writing === i}
            Close the squares
          {:else if isWritten(answer)}
            Go on writing
          {:else}
            Write it by hand
          {/if}
        </button>
        {#if writing === i}
          <div class="squares">
            {#each answer.order as word (word)}
              {#each [...(q.options[word] ?? "")] as char, c (c)}
                <div>
                  <DrawSquare
                    drawing={answer.written[word]?.[c] ?? []}
                    label="Write {char} here"
                    online={(line) => draw(i, word, c, line)}
                  />
                </div>
              {/each}
            {/each}
          </div>
          <button disabled={!history.length} onclick={() => undo(i)}>Undo</button>
          <button disabled={!isWritten(answer)} onclick={() => clear(i)}>Clear</button>
        {/if}
      {/if}
    </li>
  {/each}
</ol>

<style>
  li {
    padding: 1rem 0;
    border-bottom: 1px solid var(--rule);
  }
  .line {
    display: flex;
    align-items: baseline;
    gap: 0.9rem;
  }
  .sentence {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.3rem;
    min-height: 3rem;
    border-bottom: 2px solid var(--grid);
    font-size: 1.5rem;
  }
  .sentence button {
    border-color: transparent;
    padding: 0.2rem 0.4rem;
  }
  .words {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin: 0.75rem 0 0.5rem 1.6rem;
    font-size: 1.4rem;
  }
  .words button {
    padding: 0.25rem 0.8rem;
  }
  .words button:disabled {
    border-color: var(--rule);
    color: var(--rule);
  }
  li > .link {
    margin-left: 1.6rem;
  }
  .squares {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9rem, 1fr));
    gap: 0.6rem;
    margin: 0.75rem 0;
  }
</style>
