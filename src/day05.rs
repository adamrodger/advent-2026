use aoc_runner_derive::{aoc, aoc_generator};
use std::{collections::HashSet, str::FromStr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Backspace,
    Octal,
    Multiply(usize),
    Divide(usize),
    Append(usize),
    Replace(String, String),
}

impl FromStr for Instruction {
    type Err = ();

    /// Parses: [9] [*9] [/2] [1->9] [oct] [bksp]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[bksp]" {
            return Ok(Instruction::Backspace);
        }

        if s == "[oct]" {
            return Ok(Instruction::Octal);
        }

        let s = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

        if let Some(n) = s.strip_prefix('*') {
            return Ok(Instruction::Multiply(n.parse().unwrap()));
        }

        if let Some(n) = s.strip_prefix('/') {
            return Ok(Instruction::Divide(n.parse().unwrap()));
        }

        if let Some((a, b)) = s.split_once("->") {
            return Ok(Instruction::Replace(a.to_owned(), b.to_owned()));
        }

        let n = s.parse().unwrap();
        Ok(Instruction::Append(n))
    }
}

impl Instruction {
    pub fn transform(&self, current: usize) -> usize {
        match self {
            Instruction::Backspace => current / 10,
            Instruction::Octal => format!("{:o}", current).parse().unwrap(), // nice maths way to do this?
            Instruction::Multiply(n) => current * n,
            Instruction::Divide(n) => current / n,
            Instruction::Append(n) => current * 10 + n,
            Instruction::Replace(a, b) => current.to_string().replace(a, b).parse().unwrap(), // nice maths way to do this?
        }
    }
}

#[aoc_generator(day5)]
pub fn generator(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .map(|l| l.parse().unwrap())
        .collect()
}

#[aoc(day5, part1)]
pub fn part1(input: &[Instruction]) -> usize {
    let mut seen = HashSet::new();
    visit(0, 3, input, &mut seen);
    seen.iter().sum()
}

#[aoc(day5, part2)]
pub fn part2(input: &[Instruction]) -> usize {
    let mut seen = HashSet::new();
    visit_2(0, input, &mut seen);
    seen.iter().sum()
}

fn visit(current: usize, remaining: usize, instructions: &[Instruction], seen: &mut HashSet<usize>) {
    if remaining == 0 {
        seen.insert(current);
        return;
    }

    for i in instructions {
        let next = i.transform(current);
        visit(next, remaining - 1, instructions, seen);
    }
}

fn visit_2(current: usize, instructions: &[Instruction], seen: &mut HashSet<usize>) {
    if !seen.insert(current) {
        return;
    }

    for i in instructions {
        let next = i.transform(current);
        let next = if next < 10_000 { next } else { current };
        visit_2(next, instructions, seen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day5.txt");

    #[test]
    fn example_part1() {
        assert_eq!(part1(&generator("[9] [*9] [/2] [1->9] [oct] [bksp]")), 4268)
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(INPUT)), 26902);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(&generator("[9] [*9] [/2] [1->9] [oct] [bksp]")), 35332647)
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), 42615836);
    }
}
