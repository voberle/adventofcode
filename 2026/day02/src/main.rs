use std::io::{self, Read};

fn color_to_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color"),
    }
}

// Table of distances from each color to next one
const COLOR_TO_COLOR: [[usize; 6]; 6] = [
    // roygbv
    [6, 1, 2, 3, 4, 5], // r
    [5, 6, 1, 2, 3, 4], // o
    [4, 5, 6, 1, 2, 3], // y
    [3, 4, 5, 6, 1, 2], // g
    [2, 3, 4, 5, 6, 1], // b
    [1, 2, 3, 4, 5, 6], // v
];

fn distance_travelled(program: &str) -> usize {
    let mut dist = 0;
    let mut current_idx = color_to_index('r');
    for next_color in program.chars() {
        let next_idx = color_to_index(next_color);
        let to_travel = COLOR_TO_COLOR[current_idx][next_idx];
        dist += to_travel;
        current_idx = next_idx;
    }

    dist
}

fn longest_distance_possible(program: &str) -> usize {
    // Count the occurences of each color.
    let mut color_occurences: [usize; 6] = [0; 6];
    for next_color in program.chars() {
        let next_idx = color_to_index(next_color);
        color_occurences[next_idx] += 1;
    }

    let mut dist = 0;

    let mut current_idx = color_to_index('r');

    // While we have not done the whole program
    'outer: loop {
        let mut i = current_idx;

        // Check if there are occurrences of colors left, from furthest to closest
        loop {
            // Found occurences for the closest possible color.
            if color_occurences[i] > 0 {
                let dist_to_next = COLOR_TO_COLOR[current_idx][i];

                // If we move from a color to the same, we can optimize by consuming all occurences at once.
                if current_idx == i {
                    dist += dist_to_next * color_occurences[i];
                    color_occurences[i] = 0;
                } else {
                    dist += dist_to_next;
                    color_occurences[i] -= 1;
                }

                current_idx = i;
                break;
            }

            // Equivalent to decrementing i, wrapping around at 0.
            i = (i + 5) % 6;

            // There are no occurences left, break out.
            if i == current_idx {
                break 'outer;
            }
        }
    }

    dist
}

fn main() {
    let mut program = String::new();
    io::stdin().read_to_string(&mut program).unwrap();

    println!("Part 1: {}", distance_travelled(&program));
    println!("Part 2: {}", longest_distance_possible(&program));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(distance_travelled("obbvb"), 16);
        assert_eq!(distance_travelled("roygbv"), 11);
        assert_eq!(distance_travelled("vbgyor"), 30);
        assert_eq!(distance_travelled("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(longest_distance_possible("rybryb"), 32);
        assert_eq!(longest_distance_possible("vrvbvg"), 33);
        assert_eq!(longest_distance_possible("groovyyoyo"), 55);
        assert_eq!(longest_distance_possible("roygbvroygbvroygbv"), 103);
    }
}
