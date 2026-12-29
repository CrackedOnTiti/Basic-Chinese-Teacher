import { expect, it } from "vitest";
import type { Answer, Point } from "./api";
import { addLine } from "./exam";

it("keeps the first line of a word", () => {
  const answer = $state<Answer>({ choice: null, order: [0], written: {} });
  const line: Point[] = [
    [0, 0],
    [9, 9],
  ];
  addLine(answer, 0, 1, line);
  addLine(answer, 0, 0, line);
  expect($state.snapshot(answer.written)).toEqual({ 0: [[line], [line]] });
});
