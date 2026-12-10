use {
    crate::Part,
    aoc_runner_derive::{aoc, aoc_generator},
    std::{
        cmp::Reverse,
        collections::{BinaryHeap, HashMap, VecDeque},
        ops::Add,
    },
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
pub struct Point {
    y: usize,
    x: usize,
}

impl Add<(i32, i32)> for Point {
    type Output = Point;

    fn add(self, rhs: (i32, i32)) -> Self::Output {
        let x = (self.x as i32 + rhs.0) as usize;
        let y = (self.y as i32 + rhs.1) as usize;
        Point { x, y }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Tile {
    Wall,
    Path,
}

#[derive(Debug, Clone, Default)]
pub struct Puzzle {
    robots: Vec<Point>,
    targets: Vec<Point>, // we're assuming these 2 have the same length and order so we can zip them later
    tiles: HashMap<Point, Tile>,
}

impl Puzzle {
    /// Total of number of steps required to solve this puzzle (depending on the part)
    ///
    /// Part 1 - solve each robot individually and sum their path lengths
    /// Part 2 - solve all robots simultaneously
    pub fn total_steps(&self, part: Part) -> usize {
        match part {
            Part::One => self
                .robots
                .iter()
                .zip(self.targets.iter())
                .map(|(start, target)| *self.distances_from(*target).get(start).expect("Robot cannot reach its target"))
                .sum(),
            Part::Two => self.simultanous_path_length(),
        }
    }

    fn distances_from(&self, target: Point) -> HashMap<Point, usize> {
        let mut distances = HashMap::from([(target, 0)]);
        let mut queue = VecDeque::from([target]);

        while let Some(current) = queue.pop_front() {
            let next_distance = distances[&current] + 1;

            for delta in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                let next = current + delta;

                if matches!(self.tiles[&next], Tile::Path) && !distances.contains_key(&next) {
                    distances.insert(next, next_distance);
                    queue.push_back(next);
                }
            }
        }

        distances
    }

    /// Move all robots simultaneously following the same instruction until they're all in their own targets
    fn simultanous_path_length(&self) -> usize {
        let positions = RobotPositions {
            positions: self.robots.clone(),
        };
        let targets = RobotPositions {
            positions: self.targets.clone(),
        };
        let distances: Vec<_> = self.targets.iter().map(|&target| self.distances_from(target)).collect();

        // get the robot with the furthest distance as the heuristic for A* algorithm
        let heuristic = |pos: &RobotPositions| -> usize {
            pos.positions
                .iter()
                .zip(distances.iter())
                .map(|(position, distances)| *distances.get(position).expect("Robot cannot reach its target"))
                .max()
                .unwrap_or_default()
        };

        let mut heap = BinaryHeap::from([Reverse((heuristic(&positions), Reverse(0), positions.clone()))]);
        let mut best = HashMap::from([(positions, 0usize)]);

        while let Some(Reverse((_, Reverse(steps), current))) = heap.pop() {
            if current == targets {
                return steps;
            }

            if steps > best[&current] {
                continue;
            }

            for delta in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                let next = current
                    .positions
                    .iter()
                    .map(|&r| {
                        let n = r + delta;
                        // only move if we can
                        if matches!(self.tiles[&n], Tile::Path) { n } else { r }
                    })
                    .collect();
                let next = RobotPositions { positions: next };

                if next == current {
                    // nothing moved - no point doing this instruction
                    continue;
                }

                let next_steps = steps + 1;

                if best.get(&next).is_some_and(|&g| next_steps >= g) {
                    continue;
                }

                best.insert(next.clone(), next_steps);
                heap.push(Reverse((next_steps + heuristic(&next), Reverse(next_steps), next)));
            }
        }

        unreachable!("Couldn't find a path")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RobotPositions {
    positions: Vec<Point>,
}

#[derive(Debug, Clone)]
pub struct PuzzleSet {
    puzzles: Vec<Puzzle>,
}

impl PuzzleSet {
    pub fn total_steps(&self, part: Part) -> usize {
        self.puzzles.iter().map(|p| p.total_steps(part)).product()
    }
}

#[aoc_generator(day10)]
pub fn generator(input: &str) -> PuzzleSet {
    let mut puzzles = vec![];
    let mut puzzle = Puzzle::default();
    let mut y = 0;

    for line in input.lines() {
        if line.chars().all(|c| c.is_ascii_whitespace()) {
            // start new puzzle
            puzzles.push(puzzle);
            puzzle = Puzzle::default();
            y = 0;
            continue;
        }

        for (x, c) in line.chars().enumerate() {
            let point = Point { x, y };
            let tile = if c == '#' { Tile::Wall } else { Tile::Path };

            if c == '@' {
                puzzle.robots.push(point);
            } else if c == 'S' {
                puzzle.targets.push(point);
            }

            puzzle.tiles.insert(point, tile);
        }

        y += 1;
    }

    // forgot to insert final puzzle at first... sigh
    puzzles.push(puzzle);

    PuzzleSet { puzzles }
}

#[aoc(day10, part1)]
pub fn part1(input: &PuzzleSet) -> usize {
    input.total_steps(Part::One)
}

#[aoc(day10, part2)]
pub fn part2(input: &PuzzleSet) -> usize {
    input.total_steps(Part::Two)
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day10.txt");

    #[test]
    fn example_part1() {
        const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        assert_eq!(part1(&generator(EXAMPLE)), 48384);
    }

    #[test]
    fn test_part1() {
        // 66193920 -- low
        assert_eq!(part1(&generator(INPUT)), 43687987200);
    }

    #[test]
    fn example_part2() {
        const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        assert_eq!(part2(&generator(EXAMPLE)), 11424);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), 916164000);
    }
}
