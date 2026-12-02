use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day2)]
pub fn generator(input: &str) -> Vec<u8> {
    input
        .lines()
        .next()
        .unwrap()
        .bytes()
        .map(|b| match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        })
        .collect()
}

#[aoc(day2, part1)]
pub fn part1(input: &[u8]) -> usize {
    let mut current = 0;
    let mut total = 0;

    for &target in input {
        total += distance(current, target);
        current = target;
    }

    total
}

#[aoc(day2, part2)]
pub fn part2(input: &[u8]) -> usize {
    let mut input = input.to_vec();
    let mut current = 0;
    let mut total = 0;

    while !input.is_empty() {
        let next = *input.iter().max_by_key(|&n| distance(current, *n)).unwrap();

        // TODO: We should count the remaining number of occurrences
        // of `next` in `input` and add 6 for each additional one instead
        // of keep applying them one by one inefficiently
        total += distance(current, next);
        current = next;

        remove_first(&mut input, |&n| n == next);
    }

    total
}

/// Get the distance from one position to the next on a circular track of 6 positions
fn distance(current: u8, next: u8) -> usize {
    ((next as usize) + 5 - (current as usize)) % 6 + 1
}

// Shamelessly copied from a Reddit thread after googling for this function
fn remove_first<T, F>(vec: &mut Vec<T>, mut filter: F)
where
    F: for<'a> FnMut(&'a T) -> bool,
{
    let mut removed = false;
    vec.retain(move |item| {
        if removed || !filter(item) {
            true
        } else {
            removed = true;
            false
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day2.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(INPUT)), 3701);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), 6091);
    }
}
