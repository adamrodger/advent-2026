use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::Hash,
    str::FromStr,
};

use aoc_runner_derive::{aoc, aoc_generator};

#[derive(Debug, Clone, Eq)]
pub struct Tile {
    id: usize,
    connections: HashSet<usize>,
}

impl Hash for Tile {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl PartialEq for Tile {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl FromStr for Tile {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (id, rem) = s.split_once('-').ok_or_else(|| format!("Invalid: {s}"))?;

        let id = id.parse().map_err(|e| format!("Invalid: {e}"))?;
        let connections = rem
            .split(',')
            .map(|r| r.parse::<usize>().map_err(|e| format!("Invalid: {e}")))
            .collect::<Result<HashSet<usize>, String>>()?;

        Ok(Tile { id, connections })
    }
}

impl Tile {
    pub fn new(id: usize, first_connection: usize) -> Self {
        let mut connections = HashSet::new();
        connections.insert(first_connection);
        Self { id, connections }
    }

    pub fn is_edge(&self) -> bool {
        self.connections.len() == 3
    }

    pub fn is_corner(&self) -> bool {
        self.connections.len() == 2
    }
}

#[aoc_generator(day6)]
pub fn generator(input: &str) -> HashMap<usize, Tile> {
    let mut tiles = HashMap::new();

    for line in input.lines() {
        let (id, rem) = line.split_once('-').expect("Invalid line");
        let id = id.parse().expect("Invalid id");

        for c in rem.split(',') {
            let connection = c.parse().expect("Invalid connection");

            // insert bi-directional
            tiles
                .entry(id)
                .and_modify(|t: &mut Tile| {
                    t.connections.insert(connection);
                })
                .or_insert_with(|| Tile::new(id, connection));

            tiles
                .entry(connection)
                .and_modify(|t: &mut Tile| {
                    t.connections.insert(id);
                })
                .or_insert_with(|| Tile::new(connection, id));
        }
    }

    tiles
}

#[aoc(day6, part1)]
pub fn part1(tiles: &HashMap<usize, Tile>) -> usize {
    // let mut tiles: HashMap<usize, Tile> = input.iter().map(|t| (t.id, t.clone())).collect();

    // // set the connections to bi-directional
    // // grrrrr - might need to invent a new tile if it wasn't a top-level instruction
    // let directed_connections: Vec<(usize, usize)> = tiles
    //     .values()
    //     .flat_map(|tile| tile.connections.iter().map(|&connection| (tile.id, connection)).collect::<Vec<_>>())
    //     .collect();

    // for (from, to) in directed_connections {
    //     if let Some(tile) = tiles.get_mut(&to) {
    //         tile.connections.insert(from);
    //     } else {
    //         let id = to;
    //         let mut connections = HashSet::new();
    //         connections.insert(from);
    //         tiles.insert(to, Tile { id, connections });
    //     }
    // }

    // start from a corner and walk outwards along edge connections until you hit another corner
    // then you have a path, so you know the square's diameter
    let corner_1: &Tile = tiles.values().find(|&t| t.is_corner()).unwrap();
    let side_1 = find_side(tiles, corner_1);

    // now we have the path along one edge - find the parallel edge (every other edge + corner)
    let side_2 = tiles
        .values()
        .filter(|t| t.is_corner() && !side_1.contains(t))
        .map(|corner| find_side(tiles, corner))
        .find(|side| side.iter().filter(|tile| tile.is_corner()).all(|corner| !side_1.contains(corner)))
        .expect("No parallel side found");

    // too lazy to make sure we didn't walk a perpendicular instead of parallel side
    assert_eq!(side_1.len(), side_2.len(), "Sides must be same length");
    assert!(side_1.len() % 2 == 1, "Side must have odd length");
    assert!(!side_1.iter().any(|t| side_2.contains(t)), "Sides must not overlap");

    // now we have 2 parallel sides, we know the 'radius' (half way point). We need to go from
    // that tile 'inwards' by the 'radius' of the square
    let radius = side_1.len() / 2;
    let mid_1 = side_1[radius];
    let mid_2 = side_2[radius];
    let reachable_1 = reachable(tiles, mid_1, radius);
    let reachable_2 = reachable(tiles, mid_2, radius);

    // the only tile that both could reach should be the centre point
    reachable_1.intersection(&reachable_2).next().expect("No overlapping points").id
}

#[aoc(day6, part2)]
pub fn part2(_input: &HashMap<usize, Tile>) -> usize {
    todo!("implement day 6 part 2")
}

/// Starting at a corner, finds a side of the square (i.e. to another corner by walking the edge tiles)
fn find_side<'a>(tiles: &'a HashMap<usize, Tile>, start: &'a Tile) -> Vec<&'a Tile> {
    let mut current = start;
    let mut path = Vec::from([start]);
    let mut visited = HashSet::from([start.id]);

    loop {
        let next = current
            .connections
            .iter()
            .filter(|&t| !visited.contains(t)) // check by ID - why is by ref not working?
            .map(|c| &tiles[c])
            .find(|&c| c.is_edge() || c.is_corner())
            .expect("Should have exactly one edge to step onto");

        visited.insert(next.id);
        path.push(next);
        current = next;

        if next.is_corner() {
            break;
        }
    }

    path
}

/// find all the other tiles reachable from the starting tile in exactly the given number of steps
fn reachable<'a>(tiles: &'a HashMap<usize, Tile>, start: &'a Tile, limit: usize) -> HashSet<&'a Tile> {
    let mut found = HashSet::new();
    let mut seen = HashSet::new();
    let mut todo = VecDeque::new();

    todo.push_front((start, 0));

    while let Some((tile, steps)) = todo.pop_front() {
        if !seen.insert(tile) {
            continue;
        }

        if steps == limit {
            found.insert(tile);
            continue;
        }

        for c in tile.connections.iter() {
            let connection = &tiles[c];
            todo.push_back((connection, steps + 1));
        }
    }

    found
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day6.txt");

    #[test]
    fn example_part1() {
        const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

        assert_eq!(part1(&generator(EXAMPLE)), 6);
    }

    #[test]
    fn find_side_ends_at_a_different_corner() {
        let tiles = generator(
            "1-2,4
2-3,5
3-6
4-7",
        );
        let start = &tiles[&1];

        let side = find_side(&tiles, start);

        assert!(side.first().unwrap().is_corner());
        assert!(side.last().unwrap().is_corner());
        assert_ne!(side.first().unwrap().id, side.last().unwrap().id);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(INPUT)), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&generator(INPUT)), 0);
    }
}
