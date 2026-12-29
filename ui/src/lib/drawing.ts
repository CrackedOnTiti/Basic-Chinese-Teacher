import type { Drawing, Mark, Point, Square } from "./api";

/** The side of a writing square in its own units. */
export const SIDE = 1024;
/** Stroke data has y going up from this line. */
const BASELINE = 900;

export const glyphTransform = `translate(0 ${BASELINE}) scale(1 -1)`;

type Box = { left: number; top: number; width: number; height: number };

/** A position on screen in the units of the square. */
export function toSquare(x: number, y: number, box: Box): Point {
  const round = (n: number) => Math.round(n * 10) / 10;
  return [
    round(((x - box.left) / box.width) * SIDE),
    round(((y - box.top) / box.height) * SIDE),
  ];
}

/** An SVG path through the points. A tap becomes a dot. */
export function path(points: Point[]): string {
  const [first, ...rest] = points;
  if (!first) return "";
  return `M${first.join(" ")}` + (rest.length ? rest : [first]).map((p) => `L${p.join(" ")}`).join("");
}

export type Tone = "good" | "note" | "bad";

export function tone(mark: Mark): Tone {
  if (mark.kind === "good" || mark.kind === "slip") return "good";
  return mark.kind === "wrong" || mark.kind === "extra" ? "bad" : "note";
}

/** What to show on the correct character: strokes missed or wrong, then strokes with a note. */
export function modelTones({ glyph, verdict }: Square): Tone[] {
  const tones: Tone[] = glyph.strokes.map(() => "good");
  for (const m of verdict.marks) {
    if ("stroke" in m && m.kind !== "good") tones[m.stroke] = tone(m);
    if (m.kind === "joined") tones.fill("note", m.from, m.to + 1);
  }
  for (const s of verdict.missing) tones[s] = "bad";
  return tones;
}

function list(numbers: number[]): string {
  const sorted = [...numbers].sort((a, b) => a - b).map((n) => String(n + 1));
  const last = sorted.pop();
  return sorted.length ? `${sorted.join(", ")} and ${last}` : `${last}`;
}

/** Says in words what went wrong, worst first. */
export function remarks({ verdict, readsAs }: Square, drawing: Drawing): string[] {
  if (!drawing.length) return ["You left this square empty."];
  const strokes = (kind: Mark["kind"]) =>
    verdict.marks.flatMap((m) => (m.kind === kind && "stroke" in m ? [m.stroke] : []));
  const say = (all: number[], one: string, many: string) => {
    const found = [...new Set(all)];
    const several = found.length > 1;
    if (!found.length) return [];
    return [`${several ? "Strokes" : "Stroke"} ${list(found)} ${several ? many : one}`];
  };
  const extra = verdict.marks.filter((m) => m.kind === "extra").length;
  const joined = verdict.marks.flatMap((m) =>
    m.kind === "joined"
      ? [`Lift the pen between strokes ${m.from + 1} and ${m.to + 1}.`]
      : [],
  );
  return [
    ...(readsAs ? [`This reads as ${readsAs}.`] : []),
    ...say(verdict.missing, "is missing.", "are missing."),
    ...say(strokes("wrong"), "has the wrong shape or place.", "have the wrong shape or place."),
    ...(extra ? [extra > 1 ? `${extra} strokes too many.` : "One stroke too many."] : []),
    ...say(strokes("outOfOrder"), "came at the wrong time.", "came at the wrong time."),
    ...say(strokes("backwards"), "goes the other way.", "go the other way."),
    ...joined,
    ...say(strokes("split"), "is written in one go.", "are each written in one go."),
  ];
}
