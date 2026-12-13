use aoc_runner_derive::{aoc, aoc_generator};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone)]
pub struct Room {
    id: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

impl Room {
    /// The 4 door locations for this room
    ///
    /// Huge simplifying assumpion: even when we start to recursively tile the rooms we
    /// still only ever use the middle entrance on a given side, even though there will
    /// eventually be many of them. The input is crafted so this is true, otherwise we'd
    /// have to check every possible entrance to every other possible entrance, and that
    /// would explode out quickly
    pub fn doors(&self) -> [(Direction, Point); 4] {
        [
            (
                Direction::Above,
                Point {
                    x: self.mundane.len() / 2,
                    y: 0,
                },
            ),
            (
                Direction::Below,
                Point {
                    x: self.mundane.len() / 2,
                    y: self.mundane.len() - 1,
                },
            ),
            (
                Direction::Left,
                Point {
                    x: 0,
                    y: self.mundane.len() / 2,
                },
            ),
            (
                Direction::Right,
                Point {
                    x: self.mundane.len() - 1,
                    y: self.mundane.len() / 2,
                },
            ),
        ]
    }

    /// The possible moves from this point, staying in bounds of the room
    pub fn moves(&self, point: &Point) -> Vec<Point> {
        [Direction::Above, Direction::Below, Direction::Left, Direction::Right]
            .into_iter()
            .filter_map(|direction| self.try_move(point, direction))
            .filter(|next| self.mundane[next.y][next.x] == '.')
            .collect()
    }

    /// Try to move from the current point in the given direction, staying in bounds
    pub fn try_move(&self, current: &Point, direction: Direction) -> Option<Point> {
        match direction {
            Direction::Above => current.y.checked_sub(1).map(|y| Point { x: current.x, y }),
            Direction::Below if current.y + 1 < self.mundane.len() => Some(Point {
                x: current.x,
                y: current.y + 1,
            }),
            Direction::Left => current.x.checked_sub(1).map(|x| Point { x, y: current.y }),
            Direction::Right if current.x + 1 < self.mundane.len() => Some(Point {
                x: current.x + 1,
                y: current.y,
            }),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Above,
    Below,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(&self) -> Direction {
        match self {
            Direction::Above => Direction::Below,
            Direction::Below => Direction::Above,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    x: usize,
    y: usize,
}

#[aoc_generator(day12)]
pub fn generator(input: &str) -> Vec<Room> {
    input
        .trim()
        .split("Room \"")
        .skip(1)
        .map(|chunk| {
            let (id, layouts) = chunk.split_once("\":\n").expect("No room layout");
            let id = id.chars().next().expect("Unable to find ID char");
            let mut segments = layouts.trim_start_matches('\n').split("\n\n");

            let recursive = segments
                .next()
                .expect("No recursive segment")
                .lines()
                .map(|line| line.chars().collect())
                .collect();

            let mundane = segments
                .next()
                .expect("No mundane segment")
                .lines()
                .map(|line| line.chars().collect())
                .collect();

            Room { id, recursive, mundane }
        })
        .collect()
}

#[aoc(day12, part1)]
pub fn part1(input: &[Room]) -> usize {
    let mut distances = calculate_mundane(input);

    for _ in 0..=8 {
        distances = expand(input, &distances);
    }

    // -1 because we don't need to step out of the final room, just hit the edge
    *distances
        .get(&('T', Direction::Left, Direction::Right))
        .expect("No path from left to right for T")
        - 1
}

/// Calculate the starting point, with the distance from every side to every other possible
/// side in every room
///
/// # Returns
///
/// Lookup of (room ID, start side, end side) to distance
fn calculate_mundane(rooms: &[Room]) -> HashMap<(char, Direction, Direction), usize> {
    let mut distances = HashMap::with_capacity(rooms.len());

    // find the distance from each starting point (one per side, in the middle) to each exit point, if possible
    for room in rooms {
        for (entrance_direction, entrance) in room.doors() {
            // TODO: This does twice the work needed because if we know L to R we also know R to L without having to repeat it
            let room_distances = bfs(entrance, room);

            for (exit_direction, exit) in room.doors() {
                if entrance == exit {
                    continue;
                }

                let Some(d) = room_distances.get(&exit) else {
                    // can't get from entrance to exit - the input has lots of these
                    continue;
                };

                // +1 because we have to actually step to the next room
                distances.insert((room.id, entrance_direction, exit_direction), d + 1);
            }
        }
    }

    distances
}

/// Calculate the distance from the start point to every reachable location
fn bfs(start: Point, room: &Room) -> HashMap<Point, usize> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut seen = HashMap::from([(start, 0)]);

    while let Some((current, steps)) = queue.pop_front() {
        for next in room.moves(&current) {
            if seen.contains_key(&next) {
                continue;
            }

            seen.entry(next).or_insert(steps + 1);
            queue.push_back((next, steps + 1));
        }
    }

    seen
}

/// Expand the given distances using the room schematics, returning the new distances after expansion
fn expand(rooms: &[Room], distances: &HashMap<(char, Direction, Direction), usize>) -> HashMap<(char, Direction, Direction), usize> {
    let mut next_distances = HashMap::new();

    for room in rooms {
        for (start_direction, start) in room.doors() {
            let mut queue = VecDeque::from([(start_direction, start, 0)]);
            let mut seen = HashSet::new();

            while let Some((enter_direction, current, steps)) = queue.pop_front() {
                if !seen.insert(current) {
                    continue;
                }

                let next_id = room.recursive[current.y][current.x];

                for (exit_direction, exit_point) in room.doors() {
                    let Some(cost) = distances.get(&(next_id, enter_direction, exit_direction)) else {
                        // not possible to connect to the exit room in this direction
                        continue;
                    };

                    if steps != 0 && exit_point == current && exit_point != start {
                        let distance = steps + cost;

                        next_distances
                            .entry((room.id, start_direction, exit_direction))
                            .and_modify(|best: &mut usize| *best = (*best).min(distance))
                            .or_insert(distance);
                    }

                    if let Some(next) = room.try_move(&current, exit_direction) {
                        queue.push_back((exit_direction.opposite(), next, steps + cost));
                    }
                }
            }
        }
    }

    next_distances
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day12.txt");
    const EXAMPLE: &str = r#"
Room "T":
92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##

Room "t":
t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##

Room "9":
92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##

Room "2":
92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn example_part1() {
        assert_eq!(part1(&generator(EXAMPLE)), 19_472_200);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(INPUT)), 941_195_205_437_408);
    }
}
