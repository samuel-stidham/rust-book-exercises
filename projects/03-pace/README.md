# 03 - pace

A pace calculator for my own study schedule. Given a starting chapter and an
hours-per-day budget, it reports how many days and hours the remaining chapters
need, and whether October 31 is still reachable.

## Rules for this build

- Nothing from the book. The temperature converter, Fibonacci and Twelve Days
  are all off limits.
- Stay inside chapter 3 vocabulary. No structs, no enums, no `Vec`, no `match`,
  no `Result` handling. Reaching for a later chapter means the design is wrong,
  not that a feature is missing.
- Hardcode the inputs as constants for the first pass. Reading stdin is a
  chapter 2 skill, so bolt it on after the math is right.

## Concepts it has to demonstrate

Each one needs a real reason to be there. If it can be deleted without hurting
the program, it does not count.

- [ ] `let` and `let mut` side by side, where the difference is load-bearing
- [ ] a typed `const`
- [ ] shadowing, used somewhere it genuinely reads better than a second name
- [ ] a function returning a tuple, destructured at the call site
- [ ] a fixed-length array of per-chapter difficulty weights
- [ ] a function with typed parameters and an expression return, no `return`
- [ ] `if` as an expression on the right-hand side of a `let`
- [ ] a `loop` that breaks with a value
- [ ] a `while`
- [ ] a `for` over a range

## Where each one naturally wants to live

Shape only. If I see a better placement, take it and note why.

- The weights are one value per chapter and the chapter count never changes.
  That is what a fixed-length array is for, and it is why `Vec` would be the
  wrong tool even if I knew it yet.
- `const` fits what stays true regardless of input: how many chapters the book
  has, and the baseline hours a chapter costs before weighting.
- Total hours needed is a function of a starting index and the weights. Typed
  parameters in, a single expression out.
- Days and leftover hours are two answers to one question, computed together.
  Return them as a tuple and destructure into two names at the call site.
- Parsing a number out of text gives a string and then a number that mean the
  same thing. Shadowing is the honest way to say that, and it is the case where
  inventing a second name reads worse.
- "Ahead or behind" is a value, not a branch to execute. That belongs on the
  right of a `let`.
- Asking how many chapters fit inside a budget means consuming until I run out.
  A `loop` that breaks with the count answers it.
- `for` over a range walks the chapter indices. `while` drains a remaining
  hours counter. Notice which one I reached for first and why.

## Done when

Both answers below are written in my own words, not quoted from the book, and
`cargo clippy` is clean.

### 1. Statement versus expression

What is the difference. Why does `let x = (let y = 6);` fail. Why does a block
that ends without a semicolon evaluate to something.

_answer here_

### 2. Shadowing is not `mut`

What does each one actually change. Name a case where shadowing works and `mut`
cannot.

_answer here_

## Notes

_running notes while building_
