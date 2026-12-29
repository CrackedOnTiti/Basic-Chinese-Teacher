import { invoke } from "@tauri-apps/api/core";

export type Theme = "system" | "light" | "dark";

export interface Settings {
  examDate: string | null;
  wordsPerDay: number;
  charactersPerDay: number;
  showPinyin: boolean;
  theme: Theme;
}

export interface LessonSummary {
  lesson: number;
  title: string;
  titleZh: string;
  goal: string;
  points: number;
  pointsRight: number;
}

export interface Line {
  who?: string;
  zh: string;
  py: string;
  en: string;
}

export interface LessonPoint {
  id: string;
  name: string;
  explain: string;
  examples: Line[];
  mistake: { wrong: string; right: string; why: string };
  question: string;
  options: string[];
  right: boolean | null;
}

export interface Lesson {
  lesson: number;
  title: string;
  titleZh: string;
  goal: string;
  points: LessonPoint[];
  dialogue: Line[];
  next: number | null;
}

export interface Word {
  hanzi: string;
  pinyin: string;
  meaning: string;
  lesson: number;
}

export interface ListedWord extends Word {
  level: number | null;
  due: string | null;
}

/** Everything in learning order with its level, null when not seen yet. */
export type Levels = [item: string, level: number | null][];

export interface Daily {
  reviews: number;
  new: number;
  minutes: number;
  solid: number;
  levels: Levels;
}

export interface Overview {
  examDate: string | null;
  daysLeft: number | null;
  words: Daily;
  writing: Daily;
  charactersByExam: number | null;
  nextLesson: LessonSummary | null;
}

export interface Example {
  zh: string;
  pinyin: string;
  en: string;
}

export type Mode = "meaning" | "pinyin" | "fromPinyin" | "fromMeaning";

export type Card =
  | { kind: "new"; word: Word; example: Example | null; left: number }
  | {
      kind: "question";
      word: Word;
      mode: Mode;
      choices: { hanzi: string; label: string }[];
      left: number;
    };

export interface Feedback {
  right: boolean;
  word: Word;
  example: Example | null;
}

/** x and y in a square 1024 wide, y going down. */
export type Point = [x: number, y: number];
export type Drawing = Point[][];

export interface Glyph {
  char: string;
  /** SVG paths and middle lines, y going up from a baseline at 900. */
  strokes: string[];
  medians: Point[][];
}

export interface WritingCard {
  char: string;
  step: "trace" | "memory" | "word";
  cue: { word: string; pinyin: string; meaning: string };
  new: boolean;
  glyph: Glyph | null;
  squares: number;
  left: number;
}

export type Mark =
  | { kind: "good" | "backwards" | "outOfOrder" | "split" | "wrong"; stroke: number }
  | { kind: "joined"; from: number; to: number }
  | { kind: "extra" | "slip" };

export interface Square {
  glyph: Glyph;
  verdict: { right: boolean; marks: Mark[]; missing: number[] };
  readsAs: string | null;
}

export interface Checked {
  right: boolean;
  squares: Square[];
}

export const api = {
  overview: () => invoke<Overview>("get_overview"),
  settings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("set_settings", { settings }),
  lessons: () => invoke<LessonSummary[]>("list_lessons"),
  lesson: (lesson: number) => invoke<Lesson>("get_lesson", { lesson }),
  check: (point: string, choice: string) =>
    invoke<{ right: boolean; correct: string }>("check_point", { point, choice }),
  words: (text: string) => invoke<ListedWord[]>("search_words", { text }),
  startSession: () => invoke<Card | null>("start_session"),
  nextCard: () => invoke<Card | null>("next_card"),
  learn: (hanzi: string) => invoke<void>("learn_word", { hanzi }),
  know: (hanzi: string) => invoke<void>("know_word", { hanzi }),
  answer: (hanzi: string, choice: string | null) =>
    invoke<Feedback>("answer_word", { hanzi, choice }),
  startWriting: () => invoke<WritingCard | null>("start_writing"),
  nextCharacter: () => invoke<WritingCard | null>("next_character"),
  claim: () => invoke<void>("claim_character"),
  grade: (drawings: Drawing[]) => invoke<Checked>("grade_writing", { drawings }),
  record: (right: boolean) => invoke<void>("record_writing", { right }),
};
