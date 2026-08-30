// Where this comes from in the book (Brown University interactive edition).
//
// From chapter 3:
//   3.1 Variables and Mutability - `let mut` on both hash maps and on the
//       four accumulators below. The repeated `let result` in main is
//       shadowing, not mutation, which is the distinction 3.1 spends its
//       time on.
//   3.2 Data Types - choosing i8 for the counts, and bool as the return type.
//   3.3 Functions - typed parameters, a declared return type, and a final
//       expression with no `return` and no semicolon.
//   3.5 Control Flow - `if`, `else`, and `for` over a collection.
//
// 3.5 also covers `loop`, breaking out of a `loop` with a value, loop labels,
// and `while`. None of them are here. This algorithm walks a collection start
// to finish every time. That made `for` the honest choice, and the rest would
// have been decoration bolted on to tick a box.
//
// Reached past chapter 3 for:
//   Chapter 4, ownership and borrowing. Iterating a hash map by value takes
//       ownership of it, which is why `.values()` borrows instead. I know this
//       works. I do not fully understand it yet. Chapter 4 is where I expect
//       that to open up.
//   Chapter 8.2, Strings. Walking a string by character.
//   Chapter 8.3, Hash Maps. `HashMap`, `entry`, and `or_insert`, including the
//       "update a value based on the old value" pattern that section teaches.
//   Chapter 11, testing. `assert!`, used to check the scenarios without
//       building real test functions yet.
//   Chapter 13, iterators. `.chars()` and `.values()` produce iterators. The
//       `for` syntax is from 3.5, but what I am feeding it is not.

use std::collections::HashMap;

/*
Problem Statement:
You are given a 0-indexed string word, consisting of lowercase English letters.
You need to select one index and remove the letter at that index from word so that
the frequency of every letter present in word is equal.

Return true if it is possible to remove one letter so that the frequency of all letters
in word are equal, and false otherwise.

Note:
The frequency of a letter x is the number of times it occurs in the string.
You must remove exactly one letter and cannot choose to do nothing.

Example 1:
Input: word = "abcc"
Output: true
Explanation: Select index 3 and delete it: word becomes "abc" and each character
has a frequency of 1.

Example 2:
Input: word = "aazz"
Output: false

Example 3:
Input: word = "cccaa"
Output: true
Explanation: Select index 0, 1, or 2 to delete: word becomes "ccaa" and each character
has a frequency of 2.

Example 4:
Input: word = "bac"
Output: true

Example 5:
Input: word = "ccccaa"
Output: false

Example 6:
Input: word = "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"
Output: true

Example 7:
Input: word = "aabbc"
Output: true

Constraints:
2 <= word.length <= 100
word consists of lowercase English letters only.
*/
fn equal_frequency(_word: &str) -> bool {
    // If the length of the string is 2 then removing
    // one character will always result in equal frequency
    // since there will only be one character left.
    if _word.len() == 2 {
        return true;
    }

    // create a hashmap where the value of each key in the map
    // is the number of times that specific letter appears
    // in the string.
    let mut char_freq: HashMap<String, i8> = HashMap::new();

    // Populate the hashmap
    for c in _word.chars() {
        let key = String::from(c);
        *char_freq.entry(key).or_insert(0) += 1;
    }

    // println!("What does the char_freq HashMap look like? {:?}", char_freq);

    // Create a hashmap where the frequency is the key
    let mut freq_count: HashMap<i8, i8> = HashMap::new();
    for freq in char_freq.values() {
        *freq_count.entry(*freq).or_insert(0) += 1;
    }

    // println!(
    //     "What does the freq_count HashMap look like? {:?}",
    //     freq_count
    // );

    // All characters currently have the same frequency.
    // There are only two cases where this can still be fixed:
    //     That frequency is 1  → e.g., "abc" → remove any letter → still all 1s
    //     There is only one distinct character  → e.g., "aaa" → remove one → "aa"
    // Otherwise (like "aabb"), removing one letter creates two different frequencies.
    if freq_count.len() == 1 {
        return freq_count.contains_key(&1) || char_freq.len() == 1;
    }

    // If there are more than 2 different frequencies
    // then it is impossible to make them equal by
    // removing one character.
    if freq_count.len() > 2 {
        return false;
    }

    // Exactly two distinct frequencies at this point. Pull both entries out.
    // The Go used an index counter to tell the first pass from the second.
    // A bool says the same thing without the counter.
    let mut freq1 = 0;
    let mut count1 = 0;
    let mut freq2 = 0;
    let mut count2 = 0;
    let mut first = true;

    for (freq, count) in freq_count {
        if first {
            freq1 = freq;
            count1 = count;
            first = false;
        } else {
            freq2 = freq;
            count2 = count;
        }
    }

    // If there are exactly two distinct frequencies, only two specific patterns
    // can result in equal frequencies after removing one character:
    //   1) The higher frequency is exactly 1 greater than the lower frequency,
    //      and the higher frequency occurs only once.
    //   2) The lower frequency is 1, and it occurs only once.
    // Any other frequency configuration cannot be fixed by removing a single character.
    // Both directions are checked on purpose. Rust randomizes HashMap
    // iteration order between runs, so the loop above can put either
    // frequency into freq1. Nothing in this code decides which. Go
    // randomizes map iteration too, which is why the original had to be
    // written the same way. The rule is not to depend on HashMap order.
    if (freq1 == freq2 + 1 && count1 == 1) || (freq2 == freq1 + 1 && count2 == 1) {
        return true;
    }

    if (freq1 == 1 && count1 == 1) || (freq2 == 1 && count2 == 1) {
        return true;
    }

    false
}

fn main() {
    // I'm pulling in assert!. It's not in chapter 3. This is to test
    // my conversion from Go to idiomatic Rust, based on what's available to
    // me in chapter 3. Here I want to focus on program flow (loop and conditional)
    // In the other exercise, I didn't have a single mutable variable. I
    // wanted to use one here.

    // Scenario 1
    let result = equal_frequency("abcc");
    println!("Scenario 1: \"abcc\" -> {} (expected true)", result);
    assert!(result);

    // Scenario 2
    let result = equal_frequency("aazz");
    println!("Scenario 2: \"aazz\" -> {} (expected false)", result);
    assert!(!result);

    // Scenario 3
    let result = equal_frequency("cccaa");
    println!("Scenario 3: \"cccaa\" -> {} (expected true)", result);
    assert!(result);

    // Scenario 4
    let result = equal_frequency("bac");
    println!("Scenario 4: \"bac\" -> {} (expected true)", result);
    assert!(result);

    // Scenario 5
    let result = equal_frequency("ccccaa");
    println!("Scenario 5: \"ccccaa\" -> {} (expected false)", result);
    assert!(!result);

    // Scenario 6
    let result = equal_frequency(
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    );
    println!("Scenario 6: 100 z characters -> {} (expected true)", result);
    assert!(result);

    // Scenario 7
    let result = equal_frequency("aabbc");
    println!("Scenario 7: \"aabbc\" -> {} (expected true)", result);
    assert!(result);
}
