# Basic Chinese Practice

A small Linux desktop app to learn beginner Chinese: words, characters, handwriting, grammar and exam practice. It runs offline and keeps everything on your machine.

## Install

Get the [latest release](https://github.com/CrackedOnTiti/basic-chinese-teacher/releases/latest) for 64-bit Linux: a `.deb`, a `.rpm`, a `PKGBUILD` for Arch, or a `.tar.gz` to unpack and run. It needs WebKitGTK 4.1, so Ubuntu 24.04, Debian 13, Fedora 40 or later.

---

## What is in it

- 11 lessons with 55 points on sounds and grammar, each with examples, a common mistake and a quick check
- 264 words with spaced repetition, spread over the days before your exam
- Handwriting from memory for 295 characters, 10 new ones a day, with stroke order and your mistakes shown next to the correct character
- Mock exams: six sections, 100 points, two hours, with every mistake explained and linked to its lesson
- Practice for each section alone, and a drill for characters that look alike

---

## Tech stack

| Layer | Technology |
|---|---|
| App | Rust, Tauri 2 |
| Database | SQLite |
| Interface | Svelte, TypeScript |

---

## Build it

You need Rust, Node 22 and the WebKitGTK headers. On Debian or Ubuntu:

```sh
sudo apt install libwebkit2gtk-4.1-dev build-essential
```

On Arch:

```sh
sudo pacman -S --needed webkit2gtk-4.1 base-devel
```

Then:

```sh
npm --prefix ui ci
npm --prefix ui run build
cargo run --release
```

`packaging/build.sh` makes the packages in `dist/`.

Your progress is in `~/.local/share/basic-chinese-practice/practice.db`.

---

## Branches

`main` <- `dev` <- your branch. Open pull requests against `dev`. See `CONTRIBUTING.md`.

---

## Licence

AGPL-3.0. The stroke data in `content/strokes.json` comes from [hanzi-writer-data](https://github.com/chanind/hanzi-writer-data) and is under the Arphic Public License, see `content/strokes-LICENSE.txt`. The icon is drawn from the same data. The fonts are under the SIL Open Font License, see `ui/src/assets/fonts/LICENSE.txt`.
