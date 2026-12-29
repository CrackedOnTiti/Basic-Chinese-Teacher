export interface Syllable {
  zh: string;
  /** Empty for digits. */
  py: string;
  /** Punctuation after the character. */
  mark: string;
}

/**
 * Pairs each character with its pinyin. Punctuation stays with the character before it, so a line
 * never starts with a comma. Digits stay together.
 */
export function syllables(zh: string, py: string): Syllable[] {
  const tokens = py.split(" ");
  const out: Syllable[] = [];
  [...zh].forEach((char, i) => {
    const token = tokens[i] ?? "-";
    const last = out.at(-1);
    const digit = /\d/.test(char);
    if (token !== "-") out.push({ zh: char, py: token, mark: "" });
    else if (digit && last && /\d$/.test(last.zh)) last.zh += char;
    else if (digit || !last) out.push({ zh: char, py: "", mark: "" });
    else last.mark += char;
  });
  return out;
}

export function plural(n: number, one: string, many = `${one}s`): string {
  return `${n} ${n === 1 ? one : many}`;
}

const DAY = 24 * 60 * 60 * 1000;

/** An ISO date as "12 January 2027". */
export function longDate(iso: string): string {
  return new Intl.DateTimeFormat("en-GB", { dateStyle: "long", timeZone: "UTC" }).format(
    new Date(`${iso}T00:00:00Z`),
  );
}

/** ISO date from its parts, or null when that day does not exist. */
export function isoDate(year: number, month: number, day: number): string | null {
  const date = new Date(Date.UTC(year, month - 1, day));
  if (date.getUTCMonth() !== month - 1) return null;
  return date.toISOString().slice(0, 10);
}

/** "today", "tomorrow" or "in 3 days", counted in whole days between two ISO dates. */
export function fromNow(iso: string, today: string): string {
  const days = Math.round((Date.parse(iso) - Date.parse(today)) / DAY);
  if (days <= 0) return "today";
  return days === 1 ? "tomorrow" : `in ${days} days`;
}

export function hasHan(text: string): boolean {
  return /\p{Script=Han}/u.test(text);
}
