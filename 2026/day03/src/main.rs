use std::io::{self, Read};

#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    values: Vec<bool>,
    rows: usize,
    cols: usize,
}

impl Grid {
    fn build(input: &str) -> Self {
        let mut rows = 0;
        let values: Vec<_> = input
            .lines()
            .flat_map(|l| {
                rows += 1;
                l.chars().map(|c| c == '#').collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(values.len() % rows, 0);
        let cols = values.len() / rows;
        Self { values, rows, cols }
    }

    fn pos(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    fn col(&self, index: usize) -> usize {
        index % self.cols
    }

    fn row(&self, index: usize) -> usize {
        index / self.cols
    }
}

fn squares_count(map: &Grid) -> usize {
    let mut cnt = 0;

    for top_left_pos in 0..map.values.len() {
        if !map.values[top_left_pos] {
            continue;
        }

        // Top-left corner.
        let left_col = map.col(top_left_pos);
        let top_row = map.row(top_left_pos);

        // Check for all possible top-right corners
        for right_col in left_col + 1..map.cols {
            let top_right_pos = map.pos(top_row, right_col);
            if !map.values[top_right_pos] {
                continue;
            }

            // Check for possible bottom horizontal border.
            // There is only one as we look for a square, not a rectangle.
            let bottom_row = top_row + (right_col - left_col);
            if bottom_row >= map.rows {
                continue;
            }

            let bottom_left_pos = map.pos(bottom_row, left_col);
            let bottom_right_pos = map.pos(bottom_row, right_col);

            if map.values[bottom_left_pos] && map.values[bottom_right_pos] {
                // println!("({}, {}) - ({}, {})", top_row, left_col, top_row, right_col);
                // println!("({}, {}) - ({}, {})", bottom_row, left_col, bottom_row, right_col);
                cnt += 1;
            }
        }
    }

    cnt
}

fn all_squares_count(map: &Grid) -> usize {
    let mut cnt = 0;

    for top_left_pos in 0..map.values.len() {
        if !map.values[top_left_pos] {
            continue;
        }

        // Top-left corner.
        let top_left_col = map.col(top_left_pos);
        let top_left_row = map.row(top_left_pos);

        // Check for all possible top-right corners.
        // To find the rotated squares, we need to look for top-right corners not only on the row,
        // but in all the spots right of the top left.
        for top_right_row in top_left_row..map.rows {

            for top_right_col in top_left_col + 1..map.cols {
                let top_right_pos = map.pos(top_right_row, top_right_col);
                if !map.values[top_right_pos] {
                    continue;
                }

                // No checks needed, right is always bigger than left here.
                let diff_col = top_right_col - top_left_col;
                let diff_row = top_right_row - top_left_row;

                // Find the possible bottom horizontal border (only one as we look for a square).
                let bottom_left_row = top_left_row + diff_col;
                if bottom_left_row >= map.rows {
                    continue;
                }

                if top_left_col < diff_row {
                    continue;
                }
                let bottom_left_col = top_left_col - diff_row;

                let bottom_right_row = top_right_row + diff_col;
                if bottom_right_row >= map.rows {
                    continue;
                }

                if top_right_col < diff_row {
                    continue;
                }
                let bottom_right_col = top_right_col - diff_row;

                let bottom_left_pos = map.pos(bottom_left_row, bottom_left_col);
                let bottom_right_pos = map.pos(bottom_right_row, bottom_right_col);

                // Check of the bottom has trees.
                if map.values[bottom_left_pos] && map.values[bottom_right_pos] {
                    // println!("({}, {}) - ({}, {})", top_left_row, top_left_col, top_right_row, top_right_col);
                    // println!("({}, {}) - ({}, {})", bottom_left_row, bottom_left_col, bottom_right_row, bottom_right_col);
                    cnt += 1;
                }
            }
        }
    }

    cnt
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let map = Grid::build(&input);

    println!("Part 1: {}", squares_count(&map));
    println!("Part 2: {}", all_squares_count(&map));
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEST_1: &str = include_str!("../resources/input_test_1");
    const INPUT_TEST_2: &str = include_str!("../resources/input_test_2");
    const INPUT_TEST_3: &str = include_str!("../resources/input_test_3");
    const INPUT_TEST_4: &str = include_str!("../resources/input_test_4");
    const INPUT_TEST_5: &str = include_str!("../resources/input_test_5");
    const INPUT_TEST_6: &str = include_str!("../resources/input_test_6");
    const INPUT_TEST_7: &str = include_str!("../resources/input_test_7");
    const INPUT_TEST_8: &str = include_str!("../resources/input_test_8");
    const INPUT_TEST_9: &str = include_str!("../resources/input_test_9");
    const INPUT_TEST_10: &str = include_str!("../resources/input_test_10");

    #[test]
    fn test_part1() {
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_1)), 1);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_2)), 1);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_3)), 1);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_4)), 1);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_5)), 2);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_6)), 2);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_7)), 2);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_8)), 2);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_9)), 5);
        assert_eq!(squares_count(&Grid::build(INPUT_TEST_10)), 30);
    }

    const INPUT_TEST_21: &str = include_str!("../resources/input_test_21");
    const INPUT_TEST_22: &str = include_str!("../resources/input_test_22");
    const INPUT_TEST_23: &str = include_str!("../resources/input_test_23");
    const INPUT_TEST_24: &str = include_str!("../resources/input_test_24");
    const INPUT_TEST_25: &str = include_str!("../resources/input_test_25");
    const INPUT_TEST_26: &str = include_str!("../resources/input_test_26");
    const INPUT_TEST_27: &str = include_str!("../resources/input_test_27");
    const INPUT_TEST_28: &str = include_str!("../resources/input_test_28");

    #[test]
    fn test_part2() {
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_21)), 1);
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_22)), 1);
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_23)), 1);
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_24)), 1);
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_25)), 6);
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_26)), 6);
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_27)), 5);
        assert_eq!(all_squares_count(&Grid::build(INPUT_TEST_28)), 196);
    }
}
