import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { fromNow, hasHan, isoDate, longDate, plural, syllables } from "./text";

describe("syllables", () => {
  it("pairs characters with pinyin and keeps punctuation with the character before", () => {
    expect(syllables("很好，你呢？", "hěn hǎo - nǐ ne -")).toEqual([
      { zh: "很", py: "hěn", mark: "" },
      { zh: "好", py: "hǎo", mark: "，" },
      { zh: "你", py: "nǐ", mark: "" },
      { zh: "呢", py: "ne", mark: "？" },
    ]);
  });

  it("keeps digits together", () => {
    expect(syllables("1月12号", "- yuè - - hào")).toEqual([
      { zh: "1", py: "", mark: "" },
      { zh: "月", py: "yuè", mark: "" },
      { zh: "12", py: "", mark: "" },
      { zh: "号", py: "hào", mark: "" },
    ]);
  });
});

describe("dates", () => {
  it("reads as a long date in any time zone", () => {
    expect(longDate("2027-01-12")).toBe("12 January 2027");
  });

  it("refuses days that do not exist", () => {
    expect(isoDate(2027, 1, 12)).toBe("2027-01-12");
    expect(isoDate(2027, 2, 30)).toBeNull();
  });

  it("says how far a day is", () => {
    expect(fromNow("2027-01-01", "2027-01-01")).toBe("today");
    expect(fromNow("2027-01-02", "2027-01-01")).toBe("tomorrow");
    expect(fromNow("2027-01-04", "2026-12-31")).toBe("in 4 days");
  });
});

it("counts", () => {
  expect(plural(1, "word")).toBe("1 word");
  expect(plural(2, "new word")).toBe("2 new words");
});

it("tells Chinese from pinyin", () => {
  expect(hasHan("去 (qù)")).toBe(true);
  expect(hasHan("bú qù")).toBe(false);
});

it("the bundled font has every character of the content", () => {
  const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
  const font = new Set(read("../assets/fonts/practice-kai.txt"));
  const names = ["words", "lessons", "examples", "sentences", "characters", "reading"];
  names.push("grammar-choice", "measure-words", "lookalikes", "similar");
  const text = names.map((name) => read(`../../../content/${name}.json`)).join("");
  const missing = [...text].filter((c) => hasHan(c) && !font.has(c));
  expect(missing).toEqual([]);
});
