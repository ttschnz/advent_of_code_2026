use aoc_runner_derive::{aoc, aoc_generator};

#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<usize> {
    input
        .lines()
        .filter_map(|line| line.parse::<usize>().ok())
        .collect::<Vec<usize>>()
}

#[aoc(day1, part1)]
fn part1(input: &Vec<usize>) -> usize {
    let max_value = input.iter().max().unwrap_or(&999);
    let mut map = input
        .iter()
        .fold(vec![0; *max_value as usize], |mut map, x| {
            map[*x as usize - 1] += 1;
            map
        })
        .into_iter()
        .enumerate()
        .collect::<Vec<_>>();
    map.sort_by_key(|k| k.1);
    map.reverse();
    map[0..=2]
        .iter()
        .fold(1, |acc, (idx, _freq)| (*idx + 1) * acc)
}

#[aoc(day1, part2)]
fn part2(input: &Vec<usize>) -> usize {
    let max_value = input.iter().max().unwrap_or(&999);
    let mut map = input
        .iter()
        .fold(vec![0; *max_value as usize], |mut map, x| {
            map[*x as usize - 1] += 1;
            map
        })
        .into_iter()
        .enumerate()
        .filter(|(_idx, freq)| *freq > 0)
        .collect::<Vec<_>>();
    map.sort_by_key(|k| k.1);
    map[0..=2]
        .iter()
        .fold(1, |acc, (idx, _freq)| (*idx + 1) * acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(
            part1(&parse(
                r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
            )),
            186276
        );
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76")), 193050);
    }
}
