# Contributing

## Branches

- `main` holds released versions only. A merge from `dev` to `main` publishes a release.
- `dev` is where work lands. Every pull request targets `dev`.
- Work on `feat/*`, `fix/*`, `docs/*`, `chore/*` or `ci/*`, branched from `dev`.

## Commits

`type(scope): lowercase summary`, for example `feat(writing): hint after two wrong strokes`. Types are feat, fix, docs, test, chore, refactor and ci. Scopes are core, db, ui, writing, lessons, exam and content. One logical change per commit. Add a short body when the reason is not obvious.

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm --prefix ui run check
npm --prefix ui test
```

## Content

A wrong answer key is worse than a missing question. Every question has one right answer or lists every accepted one. Do not paste text from textbooks or course slides.
