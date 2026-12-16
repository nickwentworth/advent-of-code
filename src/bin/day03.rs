use advent_of_code::{grid::Grid, print_day, vec::Vec2};

static INPUT: &str = include_str!("../../inputs/day03.input.txt");

fn main() {
    print_day(3, day3(INPUT));
}

fn day3(input: &str) -> (u32, u32) {
    let grid = Grid::from_input(input, |ch| ch);

    // After implementing part 1, part 2 came as a more general case of problem 1,
    // so they can be solved in the same loop.

    // This almost feels like it should be a dynamic programming problem, but with
    // the shape needing to be a square, I wasn't able to find the pattern...
    // This solution being n^4 can't be thaaaat bad right? :)

    // The approach is simple, we just iterate through the grid of trees, stopping
    // whenever we find a tree. We then begin to search to the right and down from
    // that tree, building a 2D offset vector each time.

    // From that vector, we can rotate it 90deg CW to build the top-part of our square,
    // then add the two offset vectors to find our 4th point.

    // If all 3 of these points have a tree, then we've found a new square (for part 2).
    // We can then check if it's a grid-aligned square (for part 1) by checking that the
    // main offset vector is in line (vec.y == 0).

    let mut num_aligned_squares = 0;
    let mut num_rotated_squares = 0;

    for cell in grid.cells() {
        if cell.item != &'#' {
            continue;
        }

        let p_origin = Vec2::new(cell.x as i32, cell.y as i32);

        'xloop: for dx in 1.. {
            'yloop: for dy in 0.. {
                let vec_right = Vec2::new(dx, dy);
                let vec_left = vec_right.perp_cw();

                let right = grid.get(p_origin + vec_right).cloned();
                let left = grid.get(p_origin + vec_left).cloned();
                let diag = grid.get(p_origin + vec_right + vec_left).cloned();

                if right.is_none() {
                    // The only case the right point moves off the grid first is when dx
                    // was just iterated and moved off the grid, so on to the next tree
                    break 'xloop;
                } else if left.is_none() || diag.is_none() {
                    // Otherwise, we've just moved too far down, so exit the inner loop
                    break 'yloop;
                }

                if right.unwrap() == '#' && left.unwrap() == '#' && diag.unwrap() == '#' {
                    num_rotated_squares += 1;
                    if dy == 0 {
                        num_aligned_squares += 1;
                    }
                }
            }
        }
    }

    (num_aligned_squares, num_rotated_squares)
}

#[cfg(test)]
mod day3_tests {
    use super::*;

    #[test]
    fn examples() {
        // Part 1 cases
        assert_eq!(day3("#...#\n.....\n.....\n.....\n#...#").0, 1);
        assert_eq!(day3(".#..#\n.....\n.....\n.#..#\n.....").0, 1);
        assert_eq!(day3(".....\n.....\n.##..\n.##..\n.....").0, 1);
        assert_eq!(day3("#.###\n.##.#\n##.##\n.#.#.\n.##.#").0, 1);

        assert_eq!(day3("#..#\n.##.\n.##.\n#..#").0, 2);
        assert_eq!(day3("#...#\n.....\n..#.#\n.....\n#.#.#").0, 2);
        assert_eq!(
            day3("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#").0,
            2
        );
        assert_eq!(day3(".##..\n.##.#\n.....\n#.##.\n..##.").0, 2);

        assert_eq!(day3("#.#.#\n.....\n#.#.#\n.....\n#.#.#").0, 5);

        assert_eq!(day3("#####\n#####\n#####\n#####\n#####").0, 30);

        // Part 2 cases
        assert_eq!(day3("#...#\n.....\n.....\n.....\n#...#").1, 1);
        assert_eq!(day3(".#...\n....#\n.....\n#....\n...#.").1, 1);
        assert_eq!(day3("..#..\n.....\n#...#\n.....\n..#..").1, 1);
        assert_eq!(
            day3("....#..\n.......\n#......\n.......\n......#\n.......\n..#....").1,
            1
        );

        assert_eq!(
            day3("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#").1,
            6
        );
        assert_eq!(
            day3("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..").1,
            6
        );

        assert_eq!(day3("#.###\n.##.#\n##.##\n.#.#.\n.##.#").1, 5);

        assert_eq!(
            day3("#######\n#######\n#######\n#######\n#######\n#######\n#######").1,
            196
        );
    }

    #[test]
    fn input() {
        assert_eq!(day3(INPUT), (292, 1021))
    }
}
