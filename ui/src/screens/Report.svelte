<script lang="ts">
  import { onMount } from "svelte";
  import { api, type Report } from "../lib/api";
  import Compare from "../lib/Compare.svelte";
  import { EXAM_TIME, sections } from "../lib/exam";
  import Mistake from "../lib/Mistake.svelte";
  import { attempt, go } from "../lib/state.svelte";
  import { plural } from "../lib/text";

  let { id }: { id: number } = $props();

  let r = $state<Report>();
  onMount(async () => (r = await attempt(api.examReport(id))));

  const isMock = $derived(r?.kind.kind === "mock");
  const toRead = $derived(
    r?.parts
      .map((p) => ({ ...p, questions: p.questions.filter((q) => q.outcome !== "right") }))
      .filter((p) => p.questions.length) ?? [],
  );
  const hands = $derived(
    r?.parts.flatMap((p) => p.questions.flatMap((q) => q.handwriting ?? [])) ?? [],
  );
  const written = $derived(hands.reduce((sum, h) => sum + h.written, 0));
  const writtenRight = $derived(hands.reduce((sum, h) => sum + h.right, 0));
  const misses = $derived(hands.flatMap((h) => h.wrong));

  async function again() {
    const next = r && (await attempt(api.startExam(r.kind)));
    if (next !== undefined) go({ name: "paper", id: next });
  }
</script>

{#if r}
  <button class="link" onclick={() => go({ name: "exams" })}>All exams</button>
  <h1>{r.points} of {plural(r.max, "point")}</h1>
  {#if isMock}
    <p class="soft">
      {r.seconds >= EXAM_TIME
        ? "The two hours were up."
        : `In ${plural(Math.max(1, Math.round(r.seconds / 60)), "minute")}.`}
    </p>
    <table>
      <tbody>
        {#each r.parts as p, i (p.section)}
          <tr>
            <th scope="row">{i + 1}. {sections[p.section].title}</th>
            <td class="bar" aria-hidden="true">
              <span style:width="{(p.points / p.max) * 100}%"></span>
            </td>
            <td>{p.points} of {p.max}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}

  {#if written}
    <section>
      <h2>Handwriting: {writtenRight} of {plural(written, "character")} right</h2>
      <p class="soft">This does not count for the points.</p>
      <div class="misses">
        {#each misses as { square, drawing }, i (i)}<Compare {square} {drawing} />{/each}
      </div>
    </section>
  {/if}

  {#each toRead as p (p.section)}
    <section>
      <h2>{sections[p.section].title}</h2>
      <ol>
        {#each p.questions as marked, i (i)}
          <Mistake {marked} section={p.section} report={r.id} />
        {/each}
      </ol>
    </section>
  {:else}
    <p class="soft perfect">No mistakes.</p>
  {/each}

  <button class="main" onclick={again}>
    {isMock ? "Start another mock" : "Practise again"}
  </button>
{/if}

<style>
  h1 {
    margin-top: 0.5rem;
    font-size: 2.4rem;
  }
  table {
    width: 100%;
    margin-top: 1.25rem;
    border-collapse: collapse;
  }
  th,
  td {
    padding: 0.5rem 0;
    border-bottom: 1px solid var(--rule);
    font-weight: 400;
    text-align: left;
  }
  td:last-child {
    width: 6rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    width: 45%;
  }
  .bar span {
    display: block;
    height: 0.6rem;
    background: var(--red);
  }
  section {
    margin: 2.5rem 0;
  }
  .misses {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(20rem, 1fr));
    gap: 1.5rem;
    margin-top: 1rem;
  }
  .perfect {
    margin: 2rem 0;
  }
</style>
