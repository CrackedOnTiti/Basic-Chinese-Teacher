import type { Answer, ExamPart, Point, Section } from "./api";

/** Two hours, in seconds. */
export const EXAM_TIME = 2 * 60 * 60;

/** In the order of the exam, then the ones for practice only. */
export const sections: Record<Section, { title: string; task: string; size: string }> = {
  pinyin: {
    title: "Words and pinyin",
    task: "Match each word to its pinyin.",
    size: "10 words",
  },
  characters: {
    title: "Missing characters",
    task: "Pick the character that is missing. Two in the list fit nowhere.",
    size: "10 words",
  },
  measures: {
    title: "Measure words",
    task: "Pick a measure word for each sentence. You can use one more than once.",
    size: "8 sentences",
  },
  choices: {
    title: "Choices",
    task: "Pick the one that is right.",
    size: "20 questions",
  },
  reading: {
    title: "Reading",
    task: "Read the text and answer the questions.",
    size: "One text, 7 questions",
  },
  order: {
    title: "Sentences",
    task: "Put the words in order, then write the sentence by hand. Only the order counts for the points, so you can skip the writing.",
    size: "10 sentences",
  },
  lookalikes: {
    title: "Look-alikes",
    task: "Pick the right character. The others look a lot like it.",
    size: "10 characters",
  },
};

/** Whether a question has a full answer. A sentence needs all its words. */
export function isFilled(part: ExamPart, question: number): boolean {
  const answer = part.answers[question];
  if (!answer) return false;
  if (part.section !== "order") return answer.choice !== null;
  return answer.order.length === part.questions[question]?.options.length;
}

export function filled(part: ExamPart): number {
  return part.questions.filter((_, i) => isFilled(part, i)).length;
}

/** The next question without an answer after this one, going around once. */
export function nextBlank(part: ExamPart, from: number): number | null {
  const n = part.questions.length;
  for (let step = 1; step <= n; step++) {
    const i = (from + step) % n;
    if (!isFilled(part, i)) return i;
  }
  return null;
}

/** Hours, minutes and seconds, as 1:05:09. */
export function clock(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  const two = (n: number) => String(n).padStart(2, "0");
  return `${Math.floor(s / 3600)}:${two(Math.floor(s / 60) % 60)}:${two(s % 60)}`;
}

/** The text around each blank, with what goes in it. "有时候……有时候" fills two blanks. */
export function fillBlanks(prompt: string, choice: string | null): { text: string; fill?: string }[] {
  const pieces = prompt.split("_");
  const fills = pieces.length > 2 ? (choice?.split("……") ?? []) : [choice ?? ""];
  return pieces.map((text, i) =>
    i < pieces.length - 1 ? { text, fill: fills[i] ?? "" } : { text },
  );
}

/** Takes a word into the sentence, or out of it. */
export function toggleWord(answer: Answer, word: number) {
  const at = answer.order.indexOf(word);
  if (at < 0) answer.order.push(word);
  else answer.order.splice(at, 1);
}

/** Adds a line to the drawing of one character of a word. */
export function addLine(answer: Answer, word: number, char: number, line: Point[]) {
  answer.written[word] ??= [];
  // Read it again: the state holds its own copy of what was just put in.
  const drawings = answer.written[word];
  while (drawings.length <= char) drawings.push([]);
  drawings[char]?.push(line);
}
