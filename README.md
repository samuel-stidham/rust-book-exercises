# rust-book-chapter-projects

This is my attempt to learn Rust by working through the
[Brown University interactive edition](https://rust-book.cs.brown.edu/)
of The Rust Programming Language.

I decided I didn't want to write the exercises at the end of each chapter of
the Rust book. Instead I build a project for each chapter to practice and learn
the concepts that chapter presents. This repo is that idea brought to life. At
least one project per chapter, and more when the concepts are harder. More
practice leads to mastery.

Starting at chapter 3. I have run chapters 1 and 2 several times already.

A chapter is finished when I can explain its concepts in writing, not when the
code compiles.

## Rules I set for myself

- I write at least one project of my own for each chapter instead of following
  the book's examples and exercises. Each one has to demonstrate the concepts
  that chapter teaches.
- Every line of code is typed by hand. Nothing copied and pasted.
- Each project stays inside the vocabulary of its own chapter and the chapters
  before it. Reaching for a later chapter means the design is wrong, not that a
  feature is missing.
- A crate complements the project. It never replaces the Rust I am learning.
  If anything it should put me in more contact with the chapter's concepts,
  never do them for me.
- So no crate that does the chapter's job. Chapter 14 is the exception, since
  crates are its subject. Chapter 17 is forced, because Rust ships no async
  runtime in the standard library.
- A crate for something outside the chapter's subject is fine when writing it
  myself would blow up the scope. A database driver is the clear case. When I
  reach for one, the project README says why in a sentence.
- A crate that does a chapter's job unlocks once that chapter is finished. The
  bar is two questions. Does it make the code shorter and easier to reason
  about? And do I understand what it does underneath well enough to have
  written it myself? Both yes, or it waits.
- One commit per chapter.
- A chapter is not done until I pass its quizzes and can explain the core
  concept without the book open.
- Clippy is clean before a chapter gets marked finished.
- Never `cargo clippy --fix`. Read the lint, decide, then act by hand.

Typing out the book's code and watching it compile is copying. It feels like
learning and it isn't. Building something the book didn't hand me is the only
way I can tell whether the chapter actually landed.

## Goal

Finish chapters 3 through 20 by October 31, 2026. Started August 29, 2026.

This repo is public because I am reporting progress to an accountability group,
and I would rather they be able to check than take my word for it.

## Layout

    Cargo.toml            workspace root, members are a glob
    projects/
      NN-name/            one crate per project, NN is its chapter
        README.md         the spec, the concept checklist, the writeup
        src/
        tests/
    sandbox/              throwaway concept probes, not a real project
    templates/            the per-project README and Cargo manifest templates
    scripts/              scaffolding helpers

The directory is numbered so it sorts by chapter. The crate is named after the
program, so it reads `cargo run -p pace`, not `cargo run -p ch03`.

## Adding a project

    ./scripts/new-project.sh 4 borrow-audit

That creates `projects/04-borrow-audit/` with a crate named `borrow-audit`, an
empty `src/lib.rs`, a `tests/` directory, and a README from the template. The
workspace picks it up through the members glob, so the root manifest never
needs editing.

The same command adds a second project to a chapter I have already started.
`./scripts/new-project.sh 3 borrow-map` sits beside `03-pace` and sorts with
it. Harder chapters get more than one.

Then do three things by hand:

1. Fill in the spec in the new `README.md`: what the program does, which
   concepts it must demonstrate, what is off limits, and the questions I have
   to answer to call it done.
2. Add it to the index below.
3. Create `src/main.rs` myself when the program needs a binary.

## Running

    cargo run -p pace
    cargo test -p pace
    cargo clippy --workspace --all-targets

## Progress

| Ch | Topic | Projects | Status | Finished |
|----|-------|----------|--------|----------|
| 1  | getting started | - | skipped | |
| 2  | guessing game | - | skipped | |
| 3  | common concepts | `pace`, `equal-frequency` | done | 2026-08-30 |
| 4  | ownership | | not started | |
| 5  | structs | | not started | |
| 6  | enums and match | | not started | |
| 7  | modules | | not started | |
| 8  | collections | | not started | |
| 9  | error handling | | not started | |
| 10 | generics, traits, lifetimes | | not started | |
| 11 | testing | | not started | |
| 12 | io project | | not started | |
| 13 | iterators and closures | | not started | |
| 14 | cargo and crates.io (crates unlock here) | | not started | |
| 15 | smart pointers | | not started | |
| 16 | concurrency | | not started | |
| 17 | async and await | | not started | |
| 18 | oop patterns | | not started | |
| 19 | patterns and matching | | not started | |
| 20 | advanced features | | not started | |
| 21 | web server | | not started | |

## Contributions

Not accepted. The point is that I write it myself. Issues and pull requests
will be closed.
