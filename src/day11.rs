use {
    aoc_runner_derive::{aoc, aoc_generator},
    std::str::FromStr,
};

pub enum Instruction {
    Add(i64),
    AddIfLessThan(i64, i64),
    AddIfGreaterThan(i64, i64),
    Subtract(i64),
    SubtractIfLessThan(i64, i64),
    SubtractIfGreaterThan(i64, i64),
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split = s.split_ascii_whitespace().collect::<Vec<_>>();

        Ok(match split.as_slice() {
            ["acc", "=", "acc", "+", value] => Instruction::Add(value.parse().unwrap()),
            ["acc", "=", "acc", "+", value, "if", "acc", "<", threshold] => {
                Instruction::AddIfLessThan(value.parse().unwrap(), threshold.parse().unwrap())
            }
            ["acc", "=", "acc", "+", value, "if", "acc", ">", threshold] => {
                Instruction::AddIfGreaterThan(value.parse().unwrap(), threshold.parse().unwrap())
            }
            ["acc", "=", value, "-", "acc"] => Instruction::Subtract(value.parse().unwrap()),
            ["acc", "=", value, "-", "acc", "if", "acc", "<", threshold] => {
                Instruction::SubtractIfLessThan(value.parse().unwrap(), threshold.parse().unwrap())
            }
            ["acc", "=", value, "-", "acc", "if", "acc", ">", threshold] => {
                Instruction::SubtractIfGreaterThan(value.parse().unwrap(), threshold.parse().unwrap())
            }
            _ => return Err(()),
        })
    }
}

#[aoc_generator(day11)]
pub fn generator(input: &str) -> Vec<Instruction> {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}

#[aoc(day11, part1)]
pub fn part1(input: &[Instruction]) -> i64 {
    input.iter().fold(2026, |acc, i| match i {
        Instruction::Add(x) => acc + x,
        Instruction::AddIfLessThan(x, t) if acc < *t => acc + x,
        Instruction::AddIfGreaterThan(x, t) if acc > *t => acc + x,
        Instruction::Subtract(x) => x - acc,
        Instruction::SubtractIfLessThan(x, t) if acc < *t => x - acc,
        Instruction::SubtractIfGreaterThan(x, t) if acc > *t => x - acc,
        _ => acc,
    })
}

#[aoc(day11, part2)]
pub fn part2(input: &[Instruction]) -> usize {
    let mut intervals = vec![(2026, 2026)];

    // do the inverse of each instruction in reverse order, and track the possible intervals
    // of values that could have got to that stage
    //
    // the intervals can overlap so we need to merge them each time
    for instruction in input.iter().rev() {
        let mut next = Vec::with_capacity(intervals.len() * 2);

        for (lo, hi) in intervals {
            match instruction {
                Instruction::Add(x) => {
                    push_if_valid(&mut next, lo - x, hi - x);
                }
                Instruction::AddIfLessThan(x, threshold) => {
                    push_if_valid(&mut next, lo - x, (hi - x).min(threshold - 1));
                    push_if_valid(&mut next, lo.max(*threshold), hi);
                }
                Instruction::AddIfGreaterThan(x, threshold) => {
                    push_if_valid(&mut next, (lo - x).max(threshold + 1), hi - x);
                    push_if_valid(&mut next, lo, hi.min(*threshold));
                }
                Instruction::Subtract(x) => {
                    push_if_valid(&mut next, x - hi, x - lo);
                }
                Instruction::SubtractIfLessThan(x, threshold) => {
                    push_if_valid(&mut next, x - hi, (x - lo).min(threshold - 1));
                    push_if_valid(&mut next, lo.max(*threshold), hi);
                }
                Instruction::SubtractIfGreaterThan(x, threshold) => {
                    push_if_valid(&mut next, (x - hi).max(threshold + 1), x - lo);
                    push_if_valid(&mut next, lo, hi.min(*threshold));
                }
            }
        }

        intervals = merge_intervals(next);
    }

    intervals.into_iter().map(|(lo, hi)| (hi - lo + 1) as usize).sum()
}

fn push_if_valid(intervals: &mut Vec<(i64, i64)>, lo: i64, hi: i64) {
    if lo <= hi {
        intervals.push((lo, hi));
    }
}

fn merge_intervals(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if intervals.is_empty() {
        return intervals;
    }

    intervals.sort_unstable();

    let mut merged = Vec::with_capacity(intervals.len());
    let mut current = intervals[0];

    for (lo, hi) in intervals.into_iter().skip(1) {
        if lo <= current.1.saturating_add(1) {
            current.1 = current.1.max(hi);
        } else {
            merged.push(current);
            current = (lo, hi);
        }
    }

    merged.push(current);
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day11.txt");
    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn example_part1() {
        assert_eq!(part1(&generator(EXAMPLE)), 3545);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(&generator(EXAMPLE)), 40);
    }

    #[test]
    fn test_part1() {
        // 490581313046 -- too high.... wut?
        assert_eq!(part1(&generator(INPUT)), 114416610143);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), 192_157_933_204_408);
    }
}
