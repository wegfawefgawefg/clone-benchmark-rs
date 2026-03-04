# clone-benchmark-rs

Quick Rust benchmark to estimate how much cloning costs compared to borrowing/referencing.

## What You Were Doing

You were building a small executable benchmark in `src/main.rs` that compares:

- `clone()` cost for small vs large `String`
- `clone()` cost for small vs large `Vec<i32>`
- the same loop using references instead of cloning

The code runs each case for `1_000_000` iterations and prints elapsed times.

## When This Happened

Based on local file metadata from the original `testclone` folder:

- **2024-08-03 05:43 (US/Central)**: project initialized/build run
- **2024-08-03 05:49 (US/Central)**: `src/main.rs`, `Cargo.toml`, and `Cargo.lock` last edited
- **2026-03-04 03:06 (US/Central)**: only `target/` artifacts updated (likely tool/IDE/build activity)

There were no commits in the original repo, so this timeline comes from filesystem timestamps.

## What You Were Probably Trying To Accomplish

Validate whether cloning is "cheap enough" in practice and how data size changes that cost.

This is a practical "should I clone this here?" sanity check, not a full statistical benchmark suite.

## Did You Succeed?

Yes, for the intended rough comparison.

A representative run showed clone costs far above reference costs, especially for larger values:

- Small `String`: clone ~7.67ms vs reference ~0.09ms
- Large `String`: clone ~783.55ms vs reference ~0.09ms
- Small `Vec<i32>`: clone ~6.38ms vs reference ~0.11ms
- Large `Vec<i32>`: clone ~2.47s vs reference ~0.09ms

Conclusion: for these cases, cloning dominates runtime and scales with payload size; referencing is effectively near-zero by comparison.

## Repo Modernization Notes

This repo has been updated to current Rust settings:

- `edition = "2024"`
- `rust-version = "1.85"`
- uses `std::hint::black_box` (no external benchmark dependency needed for this binary)
