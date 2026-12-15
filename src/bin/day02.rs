use std::{cmp::Reverse, iter::once};

use advent_of_code::print_day;

static INPUT: &str = include_str!("../../inputs/day02.input.txt");

fn main() {
    let input = INPUT.lines().next().unwrap();
    print_day(2, day2(input));
}

fn day2(input: &str) -> (usize, usize) {
    let instructions = once('r').chain(input.chars()).collect::<Vec<_>>();

    // Part 1

    // Simply go through each pair of colors in the given instructions and compute the
    // distance to the next color.

    let given_dist = instructions
        .windows(2)
        .map(|pair| dist_between(pair[0], pair[1]))
        .sum::<usize>();

    // Part 2

    // The max distance is always a color to itself (ex: 'r' -> 'r') for a distance of 6.
    // Then after that, move to the next color (ex: 'r' -> 'v') for a distance of 5, or the
    // next best if any colors are missing frmo the instructions.

    // So to solve, we just need to sort in this maximal order. That equates to 'r' first,
    // then 'v', and so on, or simply just their computed `color_idx`.

    let mut sorted = instructions.clone();
    sorted.sort_by_key(|color| Reverse(color_idx(*color)));

    let max_dist = sorted
        .windows(2)
        .map(|pair| dist_between(pair[0], pair[1]))
        .sum::<usize>();

    (given_dist, max_dist)
}

fn color_idx(color: char) -> usize {
    match color {
        'r' => 6, // since 'r' is the starting point, this helps sorting it first for part 2
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected color: {color}"),
    }
}

fn dist_between(from: char, to: char) -> usize {
    let from_idx = color_idx(from);
    let to_idx = color_idx(to);

    if to_idx <= from_idx {
        6 + to_idx - from_idx
    } else {
        to_idx - from_idx
    }
}

#[cfg(test)]
mod day2_tests {
    use super::*;

    #[test]
    fn examples() {
        // Part 1 cases
        assert_eq!(day2("obbvb").0, 16);
        assert_eq!(day2("roygbv").0, 11);
        assert_eq!(day2("vbgyor").0, 30);
        assert_eq!(day2("vvvvvv").0, 35);

        // Part 2 cases
        assert_eq!(day2("rybryb").1, 32);
        assert_eq!(day2("vrvbvg").1, 33);
        assert_eq!(day2("groovyyoyo").1, 55);
        assert_eq!(day2("roygbvroygbvroygbv").1, 103);
    }

    #[test]
    fn input() {
        let input = INPUT.lines().next().unwrap();
        assert_eq!(day2(input), (3368, 5629));
    }
}
