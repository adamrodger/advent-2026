#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 || ! $1 =~ ^[0-9]{1,2}$ ]]; then
    echo "Usage: $0 DAY (1-25)" >&2
    exit 2
fi

day=$((10#$1))
if (( day < 1 || day > 25 )); then
    echo "Day must be between 1 and 25" >&2
    exit 2
fi

if [[ -z ${AOC_COOKIE:-} ]]; then
    echo "AOC_COOKIE is not set" >&2
    exit 1
fi

day_padded=$(printf '%02d' "$day")
module="day${day_padded}"
module_path="src/${module}.rs"
input_dir="input/2026"
input_path="${input_dir}/day${day}.txt"

if [[ -e $module_path || -e $input_path ]] || grep -qE "^mod ${module};$" src/lib.rs; then
    echo "Day ${day_padded} is already scaffolded" >&2
    exit 1
fi

mkdir -p "$input_dir"
temp_input=$(mktemp "${input_dir}/.day${day}.XXXXXX")
trap 'rm -f "$temp_input"' EXIT

curl --fail --location --silent --show-error \
    --cookie "session=${AOC_COOKIE}" \
    --output "$temp_input" \
    "https://adventofcode.com/2026/day/${day}/input"

cat > "$module_path" <<EOF
use aoc_runner_derive::{aoc, aoc_generator};

// #[aoc_generator(day${day})]
// pub fn generator(input: &str) -> Vec<Foo> {
//     input
//         .lines()
//         .map(|l| l.trim().parse().unwrap())
//         .collect()
// }

#[aoc(day${day}, part1)]
pub fn part1(_input: &str) -> usize {
    todo!("implement day ${day} part 1")
}

#[aoc(day${day}, part2)]
pub fn part2(_input: &str) -> usize {
    todo!("implement day ${day} part 2")
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day$day.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 0);
    }
}
EOF

sed -i "/^aoc_lib!/i mod ${module};" src/lib.rs
mv "$temp_input" "$input_path"
trap - EXIT

cargo fmt --all
echo "Scaffolded $modele_path and downloaded $input_path"
