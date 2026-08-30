# 03 - equal-frequency

A Rust port of a problem I already solved in Go. Given a string of lowercase
letters, decide whether removing exactly one letter can make every remaining
letter appear the same number of times.

The algorithm is settled. I worked it out in Go and I understand it cold. That
is the point. With the problem-solving already done, everything left is Rust,
which makes this a clean read on how Rust says things I can already say.

## Rules for this build

- This is a translation, not a puzzle. If I find myself rethinking the
  algorithm, I have drifted off the point.
- Write it the way Rust wants it written, not the way the Go is shaped. A
  line-for-line port teaches me nothing.
- No crates. Standard library only.
- Where the port needs something past chapter 3, say so in a comment at the
  line where a reader would ask, the same way `pace` handles its `HashMap`.

## What I am actually looking at

Not a checklist of chapter 3 constructs. These are the places where the two
languages will disagree, and the disagreement is the lesson.

- [ ] Counting occurrences. Go's map hands back a zero value and lets me
      increment a key that does not exist yet. What does Rust do instead.
- [ ] Walking a string. Go indexed bytes and converted to a rune. What is the
      Rust equivalent, and why does Rust make me pick.
- [ ] Iterating the frequency map to build the count-of-counts.
- [ ] The block where I declared four bare integers and filled them in a loop
      with an index counter. That shape almost certainly does not survive.
- [ ] Early returns. Go leans on them heavily here. Where does Rust prefer an
      expression instead.
- [ ] The function signature itself. Typed parameters, a `bool` out, and no
      `return` on the last line.

## Scenarios

Straight from the original problem statement.

| Input                | Expected |
|----------------------|----------|
| `"abcc"`             | true     |
| `"aazz"`             | false    |
| `"cccaa"`            | true     |
| `"bac"`              | true     |
| `"ccccaa"`           | false    |
| 100 `z` characters   | true     |
| `"aabbc"`            | true     |

All seven pass, or the port is wrong. The Go version is the reference.

## Done when

Both answers below are written in my own words, not quoted from the book, and
`cargo clippy` is clean.

### 1. Where Rust forced a different shape

Name one place where the Rust is not just the Go with different punctuation.
Something Rust's rules would not let me express the way I expressed it in Go,
and what the Rust version buys or costs.

_answer here_

### 2. What I reached past chapter 3 for

List what this needed that chapter 3 has not covered. For each one, which
chapter owns it, and what I now expect that chapter to be about.

_answer here_

## Notes

_running notes while building_
