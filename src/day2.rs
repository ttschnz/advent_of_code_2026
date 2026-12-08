use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
#[aoc_generator(day2)]
fn parse(input: &str) -> Vec<char> {
    input.chars().collect::<Vec<_>>()
}

fn get_colour_idx(colour: &char) -> u8 {
    match colour {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => panic!("unrecognized colour"),
    }
}

#[aoc(day2, part1)]
fn part1(input: &[char]) -> usize {
    [0usize]
        .into_iter()
        .chain(input.iter().map(|c| get_colour_idx(c) as usize))
        .tuple_windows()
        .filter_map(|(x, y)| if y > x { Some(y - x) } else { Some(y + 6 - x) })
        .sum::<usize>()
}

#[aoc(day2, part2)]
fn part2(input: &[char]) -> usize {
    let sorted = input
        .iter()
        .sorted_by_cached_key(|colour| 6 - get_colour_idx(*colour)).map(|c|c.to_owned()).collect::<Vec<_>>();
    part1(&sorted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("obbvb")), 16);
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyo")), 55);
        
    }
}
