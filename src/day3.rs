use aoc_runner_derive::{aoc, aoc_generator};
use ndarray::Array2;

enum ForestObject {
    Soil,
    Tree,
}
impl From<char> for ForestObject {
    fn from(value: char) -> Self {
        match value {
            '.' => ForestObject::Soil,
            '#' => ForestObject::Tree,
            _ => panic!("invalid object in forest"),
        }
    }
}

#[aoc_generator(day3)]
fn parse(input: &str) -> Array2<ForestObject> {
    let nrows = input.lines().count();
    let ncols = input.lines().next().map_or(0, |line| line.chars().count());

    let data = input
        .lines()
        .flat_map(|line| line.chars().map(|c| c.into()))
        .collect::<Vec<ForestObject>>();
    Array2::from_shape_vec((nrows, ncols), data).unwrap()
}

#[aoc(day3, part1)]
fn part1(input: &Array2<ForestObject>) -> usize {
    let ncols = input.ncols();
    let nrows = input.nrows();
    input
        .indexed_iter()
        .filter_map(|((row, col), item)| match item {
            ForestObject::Tree => {
                let max_size = (ncols - col).min(nrows - row);
                let mut sum = 0;
                for size in 1..max_size {
                    sum += match (
                        input.get((row + size, col)),
                        input.get((row + size, col + size)),
                        input.get((row, col + size)),
                    ) {
                        (Some(ForestObject::Tree), Some(ForestObject::Tree), Some(ForestObject::Tree)) => 1,
                        _ => 0,
                    }
                }
                Some(sum)
            }
            ForestObject::Soil => None,
        })
        .sum::<usize>()
}

#[aoc(day3, part2)]
fn part2(input: &Array2<ForestObject>) -> usize {
    let ncols = input.ncols();
    let nrows = input.nrows();
    input
        .indexed_iter()
        .filter_map(|((row, col), item)| match item {
            ForestObject::Tree => {
                let mut sum = 0;
                for dx in 1..(ncols-col) {
                    for dy in 0..(nrows-row) {
                        if dy <= col{
                            sum += match (
                                input.get((row + dy, col + dx)),
                                input.get((row + dx + dy, col + dx - dy)),
                                input.get((row + dx, col - dy)),
                            ) {
                                (Some(ForestObject::Tree), Some(ForestObject::Tree), Some(ForestObject::Tree)) => 1,
                                _ => 0,
                            }
                        }
                    }
                }
                Some(sum)
            }
            ForestObject::Soil => None,
        })
        .sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                r"#.#.#
.....
#.#.#
.....
#.#.#"
            )),
            5
        );
        assert_eq!(
            part1(&parse(
                r"#####
#####
#####
#####
#####"
            )),
            30
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(r"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..")), 6);
assert_eq!(part2(&parse(r"#######
#######
#######
#######
#######
#######
#######")), 196);

    }
}
