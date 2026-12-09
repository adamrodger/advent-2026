use {
    aoc_runner_derive::{aoc, aoc_generator},
    std::{collections::HashMap, ops::Add, str::FromStr},
};

// TODO: This should be a flags enum instead of raw u8
// bits are: top, bottom, left, right
pub type Ports = u8;

const MASK_TOP: u8 = 0b1000;
const MASK_BOTTOM: u8 = 0b0100;
const MASK_LEFT: u8 = 0b0010;
const MASK_RIGHT: u8 = 0b0001;

// a port, the opposite port, and the delta to get to the adjacent tile
const DIRECTIONS: [(Ports, Ports, (i32, i32)); 4] = [
    (MASK_TOP, MASK_BOTTOM, (0, -1)),
    (MASK_BOTTOM, MASK_TOP, (0, 1)),
    (MASK_LEFT, MASK_RIGHT, (-1, 0)),
    (MASK_RIGHT, MASK_LEFT, (1, 0)),
];

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Point {
    x: i32,
    y: i32,
}

impl Add<(i32, i32)> for Point {
    type Output = Point;

    fn add(self, rhs: (i32, i32)) -> Self::Output {
        let x = self.x + rhs.0;
        let y = self.y + rhs.1;
        Point { x, y }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight, // I've named these weird - this means "goes in the bottom right", i.e. connects on top and left
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '-' => Tile::Horizontal,
            '|' => Tile::Vertical,
            'F' => Tile::TopLeft,
            '7' => Tile::TopRight,
            'J' => Tile::BottomRight,
            'L' => Tile::BottomLeft,
            _ => unreachable!("Unexpected tile value"),
        }
    }
}

impl From<&Tile> for char {
    fn from(value: &Tile) -> Self {
        match value {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::TopLeft => 'F',
            Tile::TopRight => '7',
            Tile::BottomLeft => 'L',
            Tile::BottomRight => 'J',
        }
    }
}

impl Tile {
    /// Returns the set of ports this tile has open for connections
    pub fn ports(&self) -> Ports {
        match self {
            Tile::Obstruction => 0,  // can't connect to anything
            Tile::Damaged => 0b1111, // can potentially connect to everything
            Tile::Vertical => MASK_TOP | MASK_BOTTOM,
            Tile::Horizontal => MASK_LEFT | MASK_RIGHT,
            Tile::TopLeft => MASK_BOTTOM | MASK_RIGHT,
            Tile::TopRight => MASK_BOTTOM | MASK_LEFT,
            Tile::BottomLeft => MASK_TOP | MASK_RIGHT,
            Tile::BottomRight => MASK_TOP | MASK_LEFT,
        }
    }

    /// Can this tile connect to the given set of ports?
    pub fn connects(&self, other: Ports) -> bool {
        let ports = self.ports();
        ports & other == other
    }

    /// Creates a tile from the given set of open ports, if possible
    pub fn from_connections(ports: Ports) -> Option<Tile> {
        if ports.count_ones() != 2 {
            // we can only assome a connection if there are 2 available spaces to connect to
            // otherwise it's ambiguous
            return None;
        }

        Some(match ports {
            val if val == MASK_BOTTOM | MASK_RIGHT => Tile::TopLeft,
            val if val == MASK_BOTTOM | MASK_LEFT => Tile::TopRight,
            val if val == MASK_TOP | MASK_RIGHT => Tile::BottomLeft,
            val if val == MASK_TOP | MASK_LEFT => Tile::BottomRight,
            val if val == MASK_TOP | MASK_BOTTOM => Tile::Vertical,
            val if val == MASK_LEFT | MASK_RIGHT => Tile::Horizontal,
            _ => return None, // TODO: Isn't this unreachable? Check later
        })
    }

    /// The base score of this tile when scoring the board
    pub fn base_score(&self) -> usize {
        match self {
            Tile::Obstruction => 0,
            Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::TopLeft => 5,
            Tile::TopRight => 7,
            Tile::BottomLeft => 11,
            Tile::BottomRight => 13,
        }
    }
}

/// The puzzle board
#[derive(Debug, Clone, Default)]
pub struct Board {
    width: usize,
    height: usize,
    tiles: HashMap<Point, Tile>,
}

impl Board {
    fn adjacent(&self, point: &Point) -> [(Ports, Ports, &Tile); 4] {
        [
            (
                MASK_TOP,
                MASK_BOTTOM,
                self.tiles.get(&(*point + (0, -1))).unwrap_or(&Tile::Obstruction),
            ),
            (
                MASK_BOTTOM,
                MASK_TOP,
                self.tiles.get(&(*point + (0, 1))).unwrap_or(&Tile::Obstruction),
            ),
            (
                MASK_LEFT,
                MASK_RIGHT,
                self.tiles.get(&(*point + (-1, 0))).unwrap_or(&Tile::Obstruction),
            ),
            (
                MASK_RIGHT,
                MASK_LEFT,
                self.tiles.get(&(*point + (1, 0))).unwrap_or(&Tile::Obstruction),
            ),
        ]
    }

    /// Check which adjacent spaces are open for potential connections
    pub fn open(&self, point: &Point) -> Ports {
        self.adjacent(point)
            .into_iter()
            .filter(|(_, other_mask, tile)| tile.connects(*other_mask))
            .fold(0, |ports, (mask, _, _)| ports | mask)
    }

    /// Check which adjacent non-damaged spaces have ports connecting to this point
    pub fn dangling(&self, point: &Point) -> Ports {
        self.adjacent(point)
            .into_iter()
            .filter(|(_, other_mask, tile)| !matches!(tile, Tile::Damaged) && tile.connects(*other_mask))
            .fold(0, |ports, (mask, _, _)| ports | mask)
    }

    /// Score each placed tile on the board and return the total
    pub fn score(&self) -> usize {
        let mut total = 0;

        for y in 0..=self.height {
            for x in 0..=self.width {
                let point = Point { x: x as i32, y: y as i32 };
                let tile = self.tiles.get(&point).unwrap();

                total += tile.base_score() * (1 + y + (x * 1000));
            }
        }

        total
    }

    /// Print the board state to stdout for debugging purposes
    #[allow(dead_code)]
    pub fn print(&self) {
        let mut output = String::with_capacity(self.height * self.height + self.height);

        for y in 0..=self.height {
            for x in 0..=self.width {
                let point = Point { x: x as i32, y: y as i32 };
                let tile = self.tiles.get(&point).unwrap();
                output.push(tile.into());
            }
            output.push('\n');
        }

        println!("{output}")
    }
}

impl FromStr for Board {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tiles: HashMap<Point, Tile> = s
            .lines()
            .enumerate()
            .flat_map(|(y, l)| {
                l.chars()
                    .enumerate()
                    .map(move |(x, c)| (Point { x: x as i32, y: y as i32 }, Tile::from(c)))
            })
            .collect();

        // TODO: keep track of these as we go instead of afterwards
        let width = tiles.keys().map(|p| p.x).max().unwrap() as usize;
        let height = tiles.keys().map(|p| p.y).max().unwrap() as usize;

        Ok(Self { tiles, width, height })
    }
}

#[aoc_generator(day9)]
pub fn generator(input: &str) -> Board {
    input.parse().expect("Failed to parse board")
}

#[aoc(day9, part1)]
pub fn part1(input: &Board) -> usize {
    let mut board = input.clone();
    let mut placed = true;

    // try to keep placing new tiles until we can't place any more
    while placed {
        placed = false;

        for y in 0..=board.height {
            for x in 0..=board.width {
                let point = Point { x: x as i32, y: y as i32 };
                let tile = board.tiles.get(&point).expect("No tile at given location somehow");

                if !matches!(tile, Tile::Damaged) {
                    continue;
                }

                let replacement = Tile::from_connections(board.open(&point)).or_else(|| Tile::from_connections(board.dangling(&point)));

                if let Some(replacement) = replacement {
                    *board.tiles.get_mut(&point).expect("No tile at given location somehow") = replacement;
                    placed = true;
                }
            }
        }
    }

    //board.print();

    // score the board
    board.score()
}

#[aoc(day9, part2)]
pub fn part2(input: &Board) -> usize {
    let mut candidates: HashMap<Point, Ports> = input.tiles.iter().map(|(point, tile)| (*point, tile.ports())).collect();
    let mut placed = true;

    // try to keep placing new tiles until we can't place any more
    while placed {
        placed = false;

        for y in 0..=input.height {
            for x in 0..=input.width {
                let point = Point { x: x as i32, y: y as i32 };
                let possibilities = candidates[&point];

                if possibilities.count_ones() <= 2 {
                    // already resolved
                    continue;
                }

                let mut open = 0;
                let mut confirmed = 0;

                for (direction, opposite, delta) in DIRECTIONS {
                    if possibilities & direction == 0 {
                        // can't connect in this direction
                        continue;
                    }

                    let adjacent = point + delta;
                    let adjacent_ports = candidates.get(&adjacent).copied().unwrap_or(0);

                    if adjacent_ports & opposite != 0 {
                        // the adjacent tile has a port that can connect to this tile
                        open |= direction;

                        if adjacent_ports.count_ones() == 2 {
                            // the adjacent tile is resolved, so this direction must be resolved as well
                            confirmed |= direction;
                        }
                    }
                }

                if confirmed.count_ones() == 2 {
                    // we have a confirmed connection, so we can resolve this tile
                    open = confirmed;
                } else if confirmed.count_ones() == 1 && open.count_ones() > 2 {
                    // we have a single confirmed connection, but multiple open connections, so we can try to resolve
                    // this tile by following the confirmed connection
                    let (_, back, delta) = DIRECTIONS
                        .iter()
                        .find(|(direction, _, _)| confirmed & direction != 0)
                        .copied()
                        .expect("A single confirmed direction must exist");

                    let mut endpoint = point + delta;
                    let mut incoming = back;
                    let mut reached_unresolved = false;

                    for _ in 0..candidates.len() {
                        let Some(&ports) = candidates.get(&endpoint) else {
                            // stay in bounds
                            break;
                        };

                        if ports.count_ones() != 2 {
                            // we reached a tile that is not resolved, so we can't resolve this tile
                            reached_unresolved = ports.count_ones() > 2;
                            break;
                        }

                        let next_direction = ports & !incoming;

                        let Some((_, next_back, next_delta)) =
                            DIRECTIONS.iter().find(|(direction, _, _)| *direction == next_direction).copied()
                        else {
                            // we reached a dead end, so we can't resolve this tile
                            break;
                        };

                        endpoint = endpoint + next_delta;
                        incoming = next_back;
                    }

                    if reached_unresolved
                        && let Some((direction, _, _)) = DIRECTIONS.iter().find(|(_, _, delta)| point + *delta == endpoint)
                    {
                        // we reached an unresolved tile, so we can eliminate the direction that leads to it
                        open &= !direction;
                    }
                }

                if candidates.insert(point, open) != Some(open) {
                    placed = true;
                }
            }
        }
    }

    let mut board = input.clone();

    for (point, ports) in candidates {
        let tile = board.tiles.get_mut(&point).expect("Missing tile on board");

        if !matches!(tile, Tile::Obstruction) {
            *tile = Tile::from_connections(ports).expect("Part 2 did not resolve every tile");
        }
    }

    board.score()
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day9.txt");

    #[test]
    fn example_part1() {
        //         const EXAMPLE: &str = "...#..
        // ......
        // F...F.
        // L..7..
        // ......
        // ...#..";
        const EXAMPLE: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!(part1(&generator(EXAMPLE)), 1853455);
    }

    #[test]
    fn test_score() {
        const EXAMPLE: &str = "F-7
|#|
L-J";
        assert_eq!(part1(&generator(EXAMPLE)), 50104);
    }

    #[test]
    fn test_part1() {
        // 2688032666 -- too low
        // 5562993278 -- too low
        assert_eq!(part1(&generator(INPUT)), 8049128194);
    }

    #[test]
    fn example_part2() {
        //         const EXAMPLE: &str = "...#..
        // ......
        // F...F.
        // L..7..
        // ......
        // ...#..";
        const EXAMPLE: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!(part2(&generator(EXAMPLE)), 2663193);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), 8696750819);
    }
}
