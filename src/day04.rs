use aoc_runner_derive::aoc;

#[aoc(day4, part1)]
pub fn part1(input: &str) -> usize {
    input.lines().map(|line| check_barcode(line.as_bytes())).sum()
}

#[aoc(day4, part2)]
pub fn part2(input: &str) -> usize {
    let long_barcode: Vec<u8> = input.lines().flat_map(str::bytes).collect();
    check_barcode(&long_barcode)
}

fn check_barcode(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&s| is_valid_section_length(barcode, s))
        .unwrap()
}

fn is_valid_section_length(barcode: &[u8], section_length: usize) -> bool {
    for col in 0..section_length {
        let mut expected: Option<u8> = None;

        for &ch in barcode.iter().skip(col).step_by(section_length) {
            if ch == b'?' {
                continue;
            }

            match expected {
                None => expected = Some(ch),
                Some(prev) if prev != ch => return false,
                Some(_) => {}
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("../input/2026/day4.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 7893);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT), 1995);
    }
}
