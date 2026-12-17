use std::collections::HashSet;

use advent_of_code::print_day;

static INPUT: &str = include_str!("../../inputs/day05.input.txt");

fn main() {
    let input = INPUT.lines().next().unwrap();
    print_day(5, day5(input));
}

fn day5(input: &str) -> (u32, u32) {
    // Both part 1 and 2 follow a relatively simple approach. Just parse the input into
    // the different button types, implement the logic to apply a button press, and then
    // depth-first search according to that part's rules.

    let buttons = input
        .split(' ')
        .map(|s| Button::try_from(s).unwrap())
        .collect::<Vec<_>>();

    // Part 1: simple DFS, search up to a certain depth.
    let mut found_depth = HashSet::<u32>::new();
    dfs_depth(&buttons, &mut found_depth, 0, 3);
    let depth_sum = found_depth.into_iter().sum();

    // Part 2: also DFS, but instead of a certain depth, we're bounded by a max value.
    let mut found_max_value = HashSet::<u32>::new();
    dfs_max_value(&buttons, &mut found_max_value, 0, 9999);
    let max_value_sum = found_max_value.into_iter().sum();

    (depth_sum, max_value_sum)
}

fn dfs_depth(buttons: &[Button], found: &mut HashSet<u32>, value: u32, depth: usize) {
    if depth == 0 {
        // Failsafe, we'd only end up here if this was called with depth=0 initially
        return;
    }

    for button in buttons {
        let new_value = button.apply(value);
        found.insert(new_value);

        if depth > 1 {
            dfs_depth(buttons, found, new_value, depth - 1);
        }
    }
}

fn dfs_max_value(buttons: &[Button], found: &mut HashSet<u32>, value: u32, max_value: u32) {
    for button in buttons {
        let new_value = button.apply(value);

        // Along with checking a bounded value, also consider if we've found this value already.
        // Since a button can be pressed any number of times, that tree of presses has already
        // been evaluated by this point, and we don't need to search anymore.
        if new_value <= max_value && !found.contains(&new_value) {
            found.insert(new_value);
            dfs_max_value(buttons, found, new_value, max_value);
        }
    }
}

#[derive(Debug)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: u32) -> u32 {
        match self {
            Self::Append(a) => value * 10 + a,

            Self::Mul(a) => value * a,

            Self::Div(a) => value / a,

            Self::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),

            Self::Octal => format!("{value:o}").parse().unwrap(),

            Self::Backspace => value / 10,
        }
    }
}

impl TryFrom<&str> for Button {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let inner = value
            .strip_circumfix('[', ']')
            .ok_or("No surrounding [ ]")?;

        if let Ok(num) = inner.parse() {
            return Ok(Self::Append(num));
        }

        if inner.starts_with("*") {
            if let Some(num) = inner.strip_prefix("*").and_then(|s| s.parse().ok()) {
                return Ok(Self::Mul(num));
            }
        }

        if inner.starts_with("/") {
            if let Some(num) = inner.strip_prefix("/").and_then(|s| s.parse().ok()) {
                return Ok(Self::Div(num));
            }
        }

        if inner.contains("->") {
            let mut values = inner.split("->").flat_map(|s| s.parse());
            if let (Some(a), Some(b)) = (values.next(), values.next()) {
                return Ok(Self::Replace(a, b));
            }
        }

        if inner == "oct" {
            return Ok(Self::Octal);
        }

        if inner == "bksp" {
            return Ok(Self::Backspace);
        }

        Err(format!("Unrecognized string: {value}"))
    }
}

#[cfg(test)]
mod day5_tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(day5("[9] [*9] [/2] [1->9] [oct] [bksp]"), (4268, 35332647));
    }

    #[test]
    fn input() {
        let input = INPUT.lines().next().unwrap();
        assert_eq!(day5(input), (21665, 40020712));
    }
}
