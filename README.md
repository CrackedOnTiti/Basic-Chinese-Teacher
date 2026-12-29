# Basic Chinese Practice

A small Linux desktop app to learn beginner Chinese: words, characters, handwriting, grammar and exam practice. It runs offline and keeps everything on your machine.

> In development, no release yet.

---

## What is in it

- 10 lessons with 50 grammar points, each with examples, a common mistake and a quick check
- 264 words with spaced repetition
- Handwriting practice with stroke order for 295 characters
- Practice for typical beginner exam questions, and full mock papers

---

## Tech stack

| Layer | Technology |
|---|---|
| App | Rust, Tauri 2 |
| Database | SQLite |
| Interface | Svelte, TypeScript |

---

## Branches

`main` <- `dev` <- your branch. Open pull requests against `dev`. See `CONTRIBUTING.md`.

---

## Licence

AGPL-3.0. The stroke data in `content/strokes.json` comes from [hanzi-writer-data](https://github.com/chanind/hanzi-writer-data) and is under the Arphic Public License, see `content/strokes-LICENSE.txt`.
