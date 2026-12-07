use {
    aoc_runner_derive::{aoc, aoc_generator},
    std::{
        collections::{HashMap, HashSet},
        str::FromStr,
    },
};

pub enum Location {
    /// KNJ is at 10607,13073
    Known(String, i32, i32),

    /// GQV is -182,+241 from JBF
    Relative(String, i32, i32, String),

    /// FFRRK is between DVD and VWQTNG
    Between(String, String, String),
}

impl FromStr for Location {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split = s.split_whitespace().collect::<Vec<_>>();

        let id = split[0].to_string();

        if s.contains("is at") {
            let (x, y) = split[3].split_once(',').unwrap();
            let (x, y) = (x.parse().unwrap(), y.parse().unwrap());

            return Ok(Location::Known(id, x, y));
        }

        if s.contains("is") && s.contains("from") {
            let (x, y) = split[2].split_once(',').unwrap();
            let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
            let other = split.last().unwrap().to_string();

            return Ok(Location::Relative(id, x, y, other));
        }

        if s.contains("between") {
            return Ok(Location::Between(id, split[3].to_string(), split[5].to_string()));
        }

        Err(())
    }
}

#[aoc_generator(day7)]
pub fn generator(input: &str) -> Vec<Location> {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}

#[aoc(day7, part1)]
pub fn part1(input: &[Location]) -> String {
    let locations = input
        .iter()
        .map(|i| match i {
            Location::Known(id, _, _) => (id.as_str(), i),
            Location::Relative(id, _, _, _) => (id.as_str(), i),
            Location::Between(id, _, _) => (id.as_str(), i),
        })
        .collect();

    let mut known = HashMap::new();

    let (x, y) = locate("SHOVEL", &locations, &mut known);
    format!("{x},{y}")
}

#[aoc(day7, part2)]
pub fn part2(input: &[Location]) -> String {
    let locations = input
        .iter()
        .map(|i| match i {
            Location::Known(id, _, _) => (id.as_str(), i),
            Location::Relative(id, _, _, _) => (id.as_str(), i),
            Location::Between(id, _, _) => (id.as_str(), i),
        })
        .collect();

    let mut known = HashMap::new();

    // doesn't work because we eventually hit a node which is unknown
    let (_x, _y) = locate("X", &locations, &mut known);

    // print out all the locations that we now know about maybe?
    // let min_x = known.iter().map(|(k, v)| v.0).min().unwrap();
    // let min_y = known.iter().map(|(x, v)| v.1).min().unwrap();

    // let transformed = known.iter().map(|(k, v)| (v.0 - min_x, v.1 - min_y)).collect::<HashSet<_>>();
    // let width = transformed.iter().map(|t| t.0).max().unwrap();
    // let height = transformed.iter().map(|t| t.1).max().unwrap();

    // let mut map = String::new();

    // for y in 0..height {
    //     for x in 0..width {
    //         if transformed.contains(&(x, y)) {
    //             map.push('#');
    //         } else {
    //             map.push(' ');
    //         }
    //     }
    //     map.push('\n');
    // }

    // map

    // that was too big to read manually. try to find a point where it can form a cross with the points around it
    let deltas = [(-1, -1), (1, -1), (-1, 1), (1, 1)];
    let points = known.values().collect::<HashSet<_>>();

    for &point in points.iter() {
        let corners = deltas.map(|d| (point.0 + d.0, point.1 + d.1));

        if corners.iter().all(|c| points.contains(c)) {
            return format!("{},{}", point.0, point.1);
        }
    }

    unreachable!()
    //format!("{x},{y}")
}

fn locate<'a>(target: &'a str, locations: &'a HashMap<&'a str, &'_ Location>, known: &'_ mut HashMap<&'a str, (i32, i32)>) -> (i32, i32) {
    if let Some((x, y)) = known.get(target) {
        return (*x, *y);
    }

    let location = *locations.get(target).unwrap_or_else(|| panic!("Unknown target {target}"));

    let (x, y) = match location {
        Location::Known(_, x, y) => (*x, *y),
        Location::Relative(_, dx, dy, other) => {
            let (ox, oy) = locate(other, locations, known);
            (ox + dx, oy + dy)
        }
        Location::Between(_, left, right) => {
            let left = locate(left, locations, known);
            let right = locate(right, locations, known);
            ((left.0 + right.0) / 2, (left.1 + right.1) / 2)
        }
    };

    known.insert(target, (x, y));
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day7.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(&generator(INPUT)), "10495,13511");
    }

    #[test]
    fn test_part2() {
        let actual = part2(&generator(INPUT));

        // let file = File::create("/tmp/output.txt").unwrap();
        // let mut writer = BufWriter::new(file);
        // writer.write_all(actual.as_bytes()).unwrap();

        assert_eq!(actual, "");
    }
}
