use advent_of_code::print_day;

static INPUT: &str = include_str!("../../inputs/day04.input.txt");

fn main() {
    print_day(4, day4(INPUT));
}

fn day4(input: &str) -> (usize, usize) {
    let total_with_breaks = input.lines().map(|line| min_instr(line)).sum();

    let total_one_line = min_instr(&input.lines().collect::<String>());

    (total_with_breaks, total_one_line)
}

fn min_instr(barcode: &str) -> usize {
    if barcode.is_empty() {
        return 0;
    }

    // The idea here is that when determining the pattern for the barcode, the starting
    // characters will always take precedence in the pattern.

    // For example, the first character will always need to be in the pattern. The second
    // one as well, if it isn't the same as the first. And so on.

    // So to solve, we just repeatedly add one extra character to the pattern and check
    // if it represents the rest of the barcode.

    // The wildcard '?' characters are kept in the pattern, and only once the barcode has
    // a non-wildcard character are we forced to assign a character in our pattern.

    let chars = barcode.chars().collect::<Vec<_>>();

    'pattern: for pattern_len in 1.. {
        let mut pattern: Vec<char> = chars[0..pattern_len].to_vec();

        for scan_idx in pattern.len()..chars.len() {
            let scan_char = chars[scan_idx];

            let pattern_idx = scan_idx % pattern.len();
            let pattern_char = pattern[pattern_idx];

            match (pattern_char, scan_char) {
                // Scan is wildcard, safe to conitnue on
                (_, '?') => continue,

                // Pattern is wildcard, it has to be specified here
                ('?', _) => pattern[pattern_idx] = scan_char,

                _ => {
                    if pattern_char == scan_char {
                        // Still no issues here, characters are matching as expected
                        continue;
                    } else {
                        // This is the invalid pattern case, it needs to be expanded
                        continue 'pattern;
                    }
                }
            }
        }

        // At this point the entire barcode has been checked, the pattern is valid
        return pattern.len();
    }

    unreachable!();
}

#[cfg(test)]
mod day4_tests {
    use super::*;

    #[test]
    fn examples() {
        // Part 1 cases
        assert_eq!(min_instr("rgbrgbrgbr"), 3);
        assert_eq!(min_instr("?rv"), 2);
        assert_eq!(min_instr("o??v???y"), 5);
        assert_eq!(min_instr("??bg?v??"), 4);
        assert_eq!(min_instr("??b?????"), 1);
        assert_eq!(min_instr("???"), 1);

        // Part 2 case
        assert_eq!(
            min_instr("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            16
        );
    }

    #[test]
    fn input() {
        assert_eq!(day4(INPUT), (7904, 1613));
    }
}
