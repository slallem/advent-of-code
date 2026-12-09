// AoC 2026 - day 01
// Run (from the repo root):  _tools/rust/run.sh 2026/day01/solver2601.rs
// Run (from this folder):    ../../_tools/rust/run.sh
// Compiles with rustc -O and runs from this folder, so "input.txt" resolves.

use std::collections::HashMap;
use std::fs;

fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().parse().expect("non-integer line in input"))
        .collect()
}

// (id, occurrences) pairs, most frequent first.
fn ranked(values: &[i64]) -> Vec<(i64, usize)> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for &v in values {
        *counts.entry(v).or_insert(0) += 1;
    }
    let mut by_count: Vec<(i64, usize)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1));
    by_count
}

// Product of the three most frequent IDs.
fn part1(values: &[i64]) -> i64 {
    ranked(values).iter().take(3).map(|&(id, _)| id).product()
}

// Product of the three least frequent IDs.
fn part2(values: &[i64]) -> i64 {
    ranked(values).iter().rev().take(3).map(|&(id, _)| id).product()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input.txt");
    let values = parse(&input);

    println!("Part #1: {}", part1(&values));
    println!("Part #2: {}", part2(&values));
}
