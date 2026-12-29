import { expect, it } from "vitest";
import type { Answer, ExamPart, Section } from "./api";
import { clock, fillBlanks, filled, nextBlank, toggleWord } from "./exam";

const answer = (choice: string | null, order: number[] = []): Answer => ({
  choice,
  order,
  written: {},
});
function part(section: Section, answers: Answer[]): ExamPart {
  const questions = answers.map(() => ({ prompt: "", hint: "", options: ["a", "b"] }));
  return { section, bank: [], passage: null, questions, answers };
}

it("finds the next blank, going around once", () => {
  const p = part("choices", [answer(null), answer("a"), answer(null), answer("b")]);
  expect(filled(p)).toBe(2);
  expect(nextBlank(p, 0)).toBe(2);
  expect(nextBlank(p, 2)).toBe(0);
  expect(nextBlank(part("choices", [answer("a")]), 0)).toBeNull();
});

it("counts a sentence once all its words are placed", () => {
  expect(filled(part("order", [answer(null, [1]), answer(null, [1, 0])]))).toBe(1);
});

it("shows the time left", () => {
  expect(clock(7200)).toBe("2:00:00");
  expect(clock(309)).toBe("0:05:09");
  expect(clock(-3)).toBe("0:00:00");
});

it("fills one blank or two", () => {
  expect(fillBlanks("我_忙。", "很")).toEqual([{ text: "我", fill: "很" }, { text: "忙。" }]);
  const two = fillBlanks("_休息，_学习。", "有时候……有时候");
  expect(two.map((p) => p.fill)).toEqual(["有时候", "有时候", undefined]);
  expect(fillBlanks("_休息，_学习。", null).map((p) => p.fill)).toEqual(["", "", undefined]);
  expect(fillBlanks("今天几号？", "五号")).toEqual([{ text: "今天几号？" }]);
});

it("moves a word in and out of the sentence", () => {
  const a = answer(null, [2]);
  toggleWord(a, 0);
  expect(a.order).toEqual([2, 0]);
  toggleWord(a, 2);
  expect(a.order).toEqual([0]);
});
