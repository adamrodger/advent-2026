use crate::Part;
use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::HashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Parcel(usize);

#[aoc_generator(day1)]
pub fn generator(input: &str) -> Vec<Parcel> {
    input
        .lines()
        .map(|l| Parcel(l.trim().parse().unwrap()))
        .collect()
}

#[aoc(day1, part1)]
pub fn part1(input: &[Parcel]) -> usize {
    solve(input, Part::One)
}

#[aoc(day1, part2)]
pub fn part2(input: &[Parcel]) -> usize {
    solve(input, Part::Two)
}

fn solve(input: &[Parcel], part: Part) -> usize {
    let mut counts: HashMap<Parcel, usize> = HashMap::new();

    for &parcel in input {
        *counts.entry(parcel).or_default() += 1;
    }

    let mut ordered = counts.into_iter().collect::<Vec<_>>();
    ordered.sort_unstable_by_key(|(_, count)| *count);

    if part == Part::One {
        ordered.reverse();
    }

    ordered
        .into_iter()
        .take(3)
        .map(|(parcel, _)| parcel.0)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day1.txt");

    #[test]
    fn test_part1() {
        let parcels = generator(INPUT);
        assert_eq!(part1(&parcels), 51261734);
    }

    #[test]
    fn test_part2() {
        let parcels = generator(INPUT);
        assert_eq!(part2(&parcels), 317759715);
    }
}
