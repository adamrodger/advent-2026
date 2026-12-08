use aoc_runner_derive::{aoc, aoc_generator};

pub struct PasswordDetails {
    seed: String,
    index: usize,
    length: usize,
}

#[aoc_generator(day8)]
pub fn generator(input: &str) -> PasswordDetails {
    let mut lines = input.lines();

    let seed = lines.next().unwrap();
    let (_, seed) = seed.split_once(' ').unwrap();
    let seed = seed.to_string();

    let index = lines.next().unwrap();
    let (_, index) = index.split_once(": ").unwrap();
    let index = index.parse().unwrap();

    let length = lines.next().unwrap();
    let (_, length) = length.split_once(": ").unwrap();
    let length = length.parse().unwrap();

    PasswordDetails { seed, index, length }
}

#[aoc(day8, part1)]
pub fn part1(input: &PasswordDetails) -> String {
    let mut password = input.seed.clone();
    let mut step = 1;

    while password.len() < input.index + input.length {
        let suffix: Vec<char> = password.chars().skip(step - 1).take(step).collect();
        password.extend(suffix.iter().rev());
        step += 1;
    }

    password.chars().skip(input.index - 1).take(input.length).collect()
}

#[aoc(day8, part2)]
pub fn part2(input: &PasswordDetails) -> String {
    /*
    Had to look up hints for this one for the second day in a row... :(
    */
    let start = input.index + 100000000000000;
    let seed: Vec<char> = input.seed.chars().collect();

    (start - 1..start - 1 + input.length)
        .map(|index| seed[seed_index(index, seed.len())])
        .collect()
}

/// walk the starting index backwards, tracing where it came from, until we get
/// to an index within the original seed string
fn seed_index(mut index: usize, seed_length: usize) -> usize {
    while index >= seed_length {
        let step = (8 * (index - seed_length) + 1).isqrt().div_ceil(2);
        let group_start = seed_length + (step * (step - 1) / 2);
        let position = index - group_start;

        index = 2 * step - 2 - position;
    }

    index
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day8.txt");
    const EXAMPLE: &str = r#"Seed: abcde
Password start: 60
Password length: 8"#;

    #[test]
    fn example_part1() {
        assert_eq!(part1(&generator(EXAMPLE)), "dceacbed");
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(INPUT)), "ngtrwmtgjwmkktrw");
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(&generator(EXAMPLE)), "edebcaac");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), "ggmkngjwrtkngjmw");
    }
}
