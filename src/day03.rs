use aoc_runner_derive::{aoc, aoc_generator};
use std::{collections::HashSet, ops::Add};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tree {
    x: usize,
    y: usize,
}

impl Add<(usize, usize)> for &Tree {
    type Output = Tree;

    fn add(self, rhs: (usize, usize)) -> Self::Output {
        Tree {
            x: self.x + rhs.0,
            y: self.y + rhs.1,
        }
    }
}

#[aoc_generator(day3)]
pub fn generator(input: &str) -> HashSet<Tree> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.trim().chars().enumerate().filter_map(move |(x, c)| {
                if c == '#' { Some(Tree { x, y }) } else { None }
            })
        })
        .collect()
}

#[aoc(day3, part1)]
pub fn part1(input: &HashSet<Tree>) -> usize {
    let mut count = 0;

    let max_x = input.iter().map(|t| t.x).max().unwrap();
    let max_y = input.iter().map(|t| t.y).max().unwrap();

    for top_left in input.iter() {
        let distance_right = max_x - top_left.x;
        let distance_down = max_y - top_left.y;
        let max_size = distance_right.min(distance_down);

        if max_size == 0 {
            // on bottom or right edge already
            continue;
        }

        for d in 1..=max_size {
            let top_right = top_left + (d, 0);
            let bottom_left = top_left + (0, d);
            let bottom_right = top_left + (d, d);

            if input.contains(&top_right)
                && input.contains(&bottom_left)
                && input.contains(&bottom_right)
            {
                count += 1;
            }
        }
    }

    count
}

#[aoc(day3, part2)]
pub fn part2(input: &HashSet<Tree>) -> usize {
    let mut count = 0;

    for corner_1 in input {
        for corner_2 in input {
            if (corner_2.x, corner_2.y) <= (corner_1.x, corner_1.y) || corner_2.y <= corner_1.y {
                // corner 2 must be below and to the right of corner 1
                continue;
            }

            let dx = corner_2.x - corner_1.x;
            let dy = corner_2.y - corner_1.y;

            let (Some(x_3), Some(x_4), Some(y_3), Some(y_4)) = (
                corner_1.x.checked_sub(dy),
                corner_2.x.checked_sub(dy),
                corner_1.y.checked_add(dx),
                corner_2.y.checked_add(dx),
            ) else {
                continue;
            };

            let corner_3 = Tree { x: x_3, y: y_3 };
            let corner_4 = Tree { x: x_4, y: y_4 };

            if input.contains(&corner_3) && input.contains(&corner_4) {
                count += 1;
            }
        }
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day3.txt");

    #[test]
    fn example_part1() {
        let input = r#"#####
#####
#####
#####
#####"#;

        assert_eq!(part1(&generator(input)), 30);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(INPUT)), 273);
    }

    #[test]
    fn example_part2() {
        let input = r#"#######
#######
#######
#######
#######
#######
#######"#;

        assert_eq!(part2(&generator(input)), 196);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), 972);
    }
}
