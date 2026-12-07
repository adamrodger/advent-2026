use {
    aoc_runner_derive::{aoc, aoc_generator},
    std::{collections::HashMap, str::FromStr},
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

/// Locate the given target. If it's not yet determinable then we recurse to find its requirements until they're all known
///
/// This doesn't work for part 2 because there are a mumber of unknowns, and the input is crafted so you can't easily
/// determine them - e.g. there are multiple nodes at the same location, and sometimes coordinates are fractional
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

struct Equation<'a> {
    rhs: (f64, f64),
    terms: HashMap<&'a str, f64>,
}

impl<'a> From<&'a Location> for Equation<'a> {
    fn from(location: &'a Location) -> Self {
        let mut terms: HashMap<&'a str, f64> = HashMap::new();

        let rhs = match location {
            Location::Known(id, x, y) => {
                terms.insert(id.as_str(), 1.0);
                (*x as f64, *y as f64)
            }
            Location::Relative(id, dx, dy, other) => {
                *terms.entry(id.as_str()).or_insert(0.0) += 1.0;
                *terms.entry(other.as_str()).or_insert(0.0) -= 1.0;
                (*dx as f64, *dy as f64)
            }
            Location::Between(id, left, right) => {
                *terms.entry(id.as_str()).or_insert(0.0) += 2.0;
                *terms.entry(left.as_str()).or_insert(0.0) -= 1.0;
                *terms.entry(right.as_str()).or_insert(0.0) -= 1.0;
                (0.0, 0.0)
            }
        };

        terms.retain(|_, v| v.abs() > 1e-9);
        Self { rhs, terms }
    }
}

#[aoc(day7, part2)]
pub fn part2(input: &[Location]) -> String {
    /*
    Had to look up this one - pretty much can't take credit for it. Most people used z3
    by the looks of things, but this is a version with Gaussian elimination and no deps

    But like I say, essentially not my work at all. Wouldn't have got this one myself
     */

    let mut eqs: Vec<_> = input.iter().map(Equation::from).collect();

    for i in 0..eqs.len() {
        let Some(&pivot) = eqs[i].terms.keys().next() else {
            continue;
        };

        let coeff = eqs[i].terms[pivot];

        eqs[i].rhs.0 /= coeff;
        eqs[i].rhs.1 /= coeff;

        for val in eqs[i].terms.values_mut() {
            *val /= coeff;
        }

        let (left, right) = eqs.split_at_mut(i);
        let (pivot_eq, right) = right.split_first_mut().unwrap();

        for other in left.iter_mut().chain(right.iter_mut()) {
            let Some(&factor) = other.terms.get(pivot) else {
                continue;
            };

            other.rhs.0 -= pivot_eq.rhs.0 * factor;
            other.rhs.1 -= pivot_eq.rhs.1 * factor;

            for (&var, &c) in &pivot_eq.terms {
                let entry = other.terms.entry(var).or_insert(0.0);
                *entry -= c * factor;

                if entry.abs() <= 1e-9 {
                    other.terms.remove(var);
                }
            }
        }
    }

    let (x, y) = eqs
        .iter()
        .find(|eq| eq.terms.contains_key("X"))
        .map(|eq| eq.rhs)
        .expect("Could not solve for X");

    format!("{},{}", x.round() as i64, y.round() as i64)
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
        assert_eq!(part2(&generator(INPUT)), "14259,14236");
    }
}
