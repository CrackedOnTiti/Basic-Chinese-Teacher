# Plan

Basic Chinese Practice is a native Linux app for one learner on one machine. Offline, no account, no telemetry. First release: 0.1.0.

## Shape

```
crates/core/   all the logic: database, scheduling, papers, grading, content checks
src-tauri/     thin Tauri 2 shell, each command only calls core
ui/            Svelte 5 and TypeScript
content/       lessons, words, questions and stroke data, loaded into SQLite at first start
```

- SQLite through `rusqlite` with the bundled feature, versioned migrations. The database lives in the XDG data folder.
- Content and progress are separate tables, so a content update never touches progress. Match on stable ids: characters for words, the `id` field for grammar points. Give the questions ids when importing.
- Fonts are bundled. Subset the Chinese font to what `content/` uses.
- Handwriting uses `hanzi-writer` with `content/strokes.json`, no network.
- Light and dark. Look: Chinese character practice paper, red on white, one large character in its grid as the main picture.

## Order of work

One milestone is one or more pull requests to `dev`.

### 1. Shell, lessons and words (done)

- Workspace, database, content import, CI.
- Lessons: all of `content/lessons.json`, in order, with pinyin that can be hidden, the check for each point and the dialogue. Always optional.
- Words: daily session with review and new words, word list with search in characters, English and pinyin without tones.

Questions get harder with the level: meaning, pinyin, characters from pinyin, characters from meaning. A new word is shown with an example, then asked twice, a few cards apart, before it moves up. Every word has an example sentence, from a lesson or from `content/examples.json`.

A day starts at 4 in the morning, so a late session counts for the evening before.

Scheduling: levels 0 to 5, next review after 0, 1, 2, 3, 5 and 7 days. A right answer moves up at most one level a day. A wrong answer drops to 0 and comes back a few cards later. "I already know this" sets level 4. A word is solid from level 3. With an exam date set, nothing is scheduled after the day before, and new words per day are the ones left divided by the days left minus three. The next review is computed from the last answer, so moving the exam date moves every review.

### 2. Handwriting

Four levels for each character, up after a clean pass and down after a fail:

1. Watch the stroke order, then trace over the outline.
2. Outline hidden, hint after two wrong strokes.
3. From pinyin and meaning, no hint.
4. Inside a whole word or sentence, one grid square per character.

- Follow the order in `content/characters.json`: characters used in the sentences first, then by lesson.
- Its schedule is separate from word recognition.
- Works with a mouse, a touchscreen and a pen tablet, through pointer events. Large drawing area. The page never scrolls while drawing.

### 3. Exam practice

Six sections, 100 points, two hours:

| Section | Questions | Points each | Content |
|---|---|---|---|
| Match words to pinyin | 10 | 1 | `words.json` |
| Pick the missing character from a bank, from pinyin | 10 | 2 | `words.json` |
| Pick the measure word from a bank | 8 | 2 | `measure-words.json` |
| Three-option choice | 20 | 1 | `grammar-choice.json` |
| Reading, pinyin on the text but not on the questions | 7 | 2 | `reading.json` |
| Put words in order, then write the sentence by hand | 10 | 2 | `sentences.json` |

- Each section can be practised alone. A mock draws all six, runs a clock and survives a restart.
- Questions answered wrong come back first, then new ones, then the oldest.
- A wrong grammar answer links to its lesson point.
- Lookalike drill from `lookalikes.json`.

### 4. Release

A merge to `main` runs a workflow that reads the version, creates the tag and publishes a GitHub release with a `.tar.gz` of the binary, a `.deb`, a `.rpm` and SHA256SUMS. It does nothing if the tag exists. Add an Arch `PKGBUILD` in `packaging/`.

## Later

More lessons past beginner level, audio, more questions, Windows and macOS builds.

## Content rules

- 他 and 她 share a pinyin, never offer both for a pinyin prompt. Same for any other pair.
- `similar.json` lists the pairs below and more. Add to it when two words could answer the same prompt.
- 块 and 元, 爸爸 and 父亲, 号 and 日 overlap in meaning, never offer both for a meaning prompt.
- `alsoAccepted` in `sentences.json` lists other valid orders. If a valid one is missing, add it.
- `wrong` in a lesson's `mistake` is shown as a mistake, never as a model.

## Tests that must exist

- Content: every character in `words.json` and `sentences.json` has stroke data, pinyin count matches character count in lessons and readings, no wrong option equals a right one, no duplicate options.
- Scheduling: every rule above.
- Papers: a perfect mock scores 100 and an empty one 0, many random papers have no ambiguous pinyin.
- Migrations: progress survives a content update.
