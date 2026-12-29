import { api, type Settings } from "./api";

export type Screen =
  | { name: "today" }
  | { name: "session" }
  | { name: "writing" }
  | { name: "lessons" }
  /** `point` is scrolled into view, `report` is the exam to go back to. */
  | { name: "lesson"; lesson: number; point?: string | null; report?: number }
  | { name: "exams" }
  | { name: "paper"; id: number }
  | { name: "report"; id: number }
  | { name: "words" }
  | { name: "settings" };

export const app = $state({
  screen: { name: "today" } as Screen,
  settings: null as Settings | null,
  error: "",
});

export function go(screen: Screen) {
  app.screen = screen;
  app.error = "";
  window.scrollTo(0, 0);
}

/** Runs a call to the core and shows its error, if any. Returns undefined when it failed. */
export async function attempt<T>(call: Promise<T>): Promise<T | undefined> {
  try {
    return await call;
  } catch (e) {
    app.error = String(e);
    return undefined;
  }
}

export async function updateSettings(change: Partial<Settings>) {
  if (!app.settings) return;
  const before = $state.snapshot(app.settings);
  const next = { ...before, ...change };
  app.settings = next;
  app.error = "";
  try {
    await api.saveSettings(next);
  } catch (e) {
    app.settings = before;
    app.error = String(e);
  }
}
