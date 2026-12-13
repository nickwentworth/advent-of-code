use std::collections::HashMap;

use advent_of_code::print_day;

fn main() {
    print_day(1, day1());
}

static INPUT: &str = include_str!("../../inputs/day01.input.txt");

pub fn day1() -> (u32, u32) {
    let mut id_counts = HashMap::<u32, usize>::new();

    INPUT.lines().for_each(|id_str| {
        let id = id_str.parse::<u32>().unwrap();
        *id_counts.entry(id).or_insert(0) += 1;
    });

    let mut id_counts_asc = id_counts.into_iter().collect::<Vec<_>>();
    id_counts_asc.sort_by_key(|entry| entry.1);

    let top_3 = id_counts_asc
        .iter()
        .rev()
        .map(|entry| entry.0)
        .take(3)
        .product::<u32>();

    let bot_3 = id_counts_asc
        .iter()
        .map(|entry| entry.0)
        .take(3)
        .product::<u32>();

    (top_3, bot_3)
}
