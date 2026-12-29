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
- Handwriting is drawn and graded by the app itself with `content/strokes.json`, no network. `hanzi-writer` corrects each stroke as it is drawn, which gives the character away.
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

### 2. Handwriting (done)

A daily session of its own, next to the words, with its own schedule and the same levels. Writing from memory is the goal, tracing is only the way in.

- A new character is traced once over its outline, next to the stroke order. Three cards later it is written from its pinyin and meaning on an empty square, and once more later on.
- Reviews are always from memory. From level 3 the character is asked inside a whole word when every character of the word was started, one square each. A right word counts for all its characters.
- After a mistake: trace once more, then from memory again a few cards later.
- "I can already write this" skips the tracing, but it has to be written once from memory.
- 10 new characters a day by default, in the order of `content/characters.json`: characters used in the sentences first, then by lesson. None on the last two days before the exam, or on the day itself.
- The first screen shows a time for words and for writing. It follows the learner's own pace.
- Mouse, touchscreen and pen, through pointer events. The page never scrolls while drawing.

Grading looks at the whole character after it is written, never at a stroke on its own. The drawing is moved and scaled onto the model, each line is paired with a stroke, and what is left is compared.

- Wrong: a stroke missing, too many, turned, far too short, or in the wrong place, or a character that reads as another one.
- Pointed out but still right: wrong order, wrong direction, two strokes joined, one stroke in two parts. None of these show on paper.
- The learner has the last word and can count any result as right or wrong.

### 3. Exam practice (done)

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
- The questions, measure words and choices never show pinyin, whatever the settings say.
- An accepted measure word that is not the best one gets the points, with a warning that the teacher may expect the other.
- In the last section only the order counts for the points. The writing can be skipped, and its result is shown apart.
- The clock only runs while the mock is on screen. Every answer is saved at once.
- A paper is stored with its questions, so new content never changes one that was started.

### 4. Release (done)

A merge to `main` runs a workflow that reads the version, creates the tag and publishes a GitHub release with a `.tar.gz` of the binary, a `.deb`, a `.rpm` and SHA256SUMS. It does nothing if the tag exists, so raise the version in `Cargo.toml` and `Cargo.lock` for a new release. The release also has an Arch `PKGBUILD` that installs the `.tar.gz`.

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
- Grading: hurried and clumsy writing of every character passes, and a missing, extra, turned or shrunk stroke does not.
- Papers: a perfect mock scores 100 and an empty one 0, many random papers have no ambiguous pinyin.
- Migrations: progress survives a content update.
