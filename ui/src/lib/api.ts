import { invoke } from "@tauri-apps/api/core";

export type Theme = "system" | "light" | "dark";

export interface Settings {
  examDate: string | null;
  wordsPerDay: number;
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

export interface Overview {
  examDate: string | null;
  daysLeft: number | null;
  reviews: number;
  newWords: number;
  solid: number;
  words: [hanzi: string, level: number | null][];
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
};
