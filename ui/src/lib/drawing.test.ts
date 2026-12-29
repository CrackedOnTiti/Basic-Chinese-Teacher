import { describe, expect, it } from "vitest";
import type { Mark, Square } from "./api";
import { modelTones, path, remarks, toSquare } from "./drawing";

function square(marks: Mark[], missing: number[] = [], readsAs: string | null = null): Square {
  const glyph = { char: "三", strokes: ["", "", ""], medians: [] };
  return { glyph, verdict: { right: false, marks, missing }, readsAs };
}
const drawn = [[[0, 0]]] as [number, number][][];

it("maps the screen to the square, whatever its size", () => {
  const box = { left: 100, top: 50, width: 512, height: 512 };
  expect(toSquare(100, 50, box)).toEqual([0, 0]);
  expect(toSquare(356, 306, box)).toEqual([512, 512]);
});

it("draws a tap as a dot", () => {
  expect(path([[5, 6]])).toBe("M5 6L5 6");
  expect(path([])).toBe("");
});

describe("a graded character", () => {
  it("colours missing and wrong strokes on the model", () => {
    const s = square([{ kind: "wrong", stroke: 0 }, { kind: "good", stroke: 1 }], [2]);
    expect(modelTones(s)).toEqual(["bad", "good", "bad"]);
    expect(modelTones(square([{ kind: "joined", from: 1, to: 2 }]))).toEqual([
      "good",
      "note",
      "note",
    ]);
  });

  it("says what went wrong", () => {
    expect(remarks(square([{ kind: "extra" }], [0, 2]), drawn)).toEqual([
      "Strokes 1 and 3 are missing.",
      "One stroke too many.",
    ]);
    expect(remarks(square([{ kind: "outOfOrder", stroke: 1 }], [], "王"), drawn)).toEqual([
      "This reads as 王.",
      "Stroke 2 came at the wrong time.",
    ]);
    const split: Mark = { kind: "split", stroke: 1 };
    expect(remarks(square([split, split]), drawn)).toEqual(["Stroke 2 is written in one go."]);
  });

  it("does not list every stroke of an empty square", () => {
    expect(remarks(square([], [0, 1, 2]), [])).toEqual(["You left this square empty."]);
  });
});
