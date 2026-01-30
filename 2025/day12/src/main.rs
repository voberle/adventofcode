use std::io::{self, Read};

use itertools::Itertools;

struct Present([bool; 9]);

impl Present {
    fn build(s: &str) -> Self {
        // let lines: Vec<_> = s.lines().collect();
        // assert_eq!(lines.len(), 4);
        // let line1: Vec<bool> = lines[1].chars().map(|c| c == '#').collect();
        // let line2: Vec<bool> = lines[2].chars().map(|c| c == '#').collect();
        // let line3: Vec<bool> = lines[3].chars().map(|c| c == '#').collect();
        // Self([
        //     line1[0], line1[1], line1[2], line2[0], line2[1], line2[2], line3[0], line3[1],
        //     line3[2],
        // ])

        Self(
            s.chars()
                .filter_map(|c| {
                    if c == '#' {
                        Some(true)
                    } else if c == '.' {
                        Some(false)
                    } else {
                        None
                    }
                })
                .collect_array()
                .unwrap(),
        )
    }

    fn print(&self) {
        fn b2c(b: bool) -> char {
            if b { '#' } else { '.' }
        }
        for i in 0..3 {
            let i = i * 3;
            println!(
                "{}{}{}",
                b2c(self.0[i]),
                b2c(self.0[i + 1]),
                b2c(self.0[i + 2])
            );
        }
    }

    fn size(&self) -> usize {
        self.0.iter().filter(|d| **d).count()
    }
}

struct Region {
    width: usize,
    length: usize,
    shapes: Vec<usize>,
}

impl Region {
    fn build(s: &str) -> Self {
        let (dims, shapes_str) = s.split(": ").collect_tuple().unwrap();
        let (width, length) = dims
            .split('x')
            .map(|v| v.parse().unwrap())
            .collect_tuple()
            .unwrap();
        let shapes: Vec<_> = shapes_str
            .split_ascii_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        Self {
            width,
            length,
            shapes,
        }
    }
}

fn build(input: &str) -> (Vec<Present>, Vec<Region>) {
    let parts: Vec<_> = input.split("\n\n").collect();
    let presents: Vec<_> = parts[..parts.len() - 1]
        .iter()
        .map(|p| Present::build(p))
        .collect();
    let regions: Vec<_> = parts.last().unwrap().lines().map(Region::build).collect();
    (presents, regions)
}

fn regions_that_fit(presents: &[Present], regions: &[Region]) -> usize {
    for (index, present) in presents.iter().enumerate() {
        println!("{index}:");
        present.print();
    }

    let mut regions_without_min_size = 0;
    for region in regions {
        let size_needed: usize = region
            .shapes
            .iter()
            .enumerate()
            .map(|(shape_index, shape_count)| presents[shape_index].size() * shape_count)
            .sum();
        let region_size = region.width * region.length;
        println!("Region size {region_size}, size needed {size_needed}");

        if size_needed > region_size {
            regions_without_min_size += 1;
        }
    }

    println!("Regions total: {}", regions.len());
    println!("Regions without min size: {regions_without_min_size}");
    0
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let (presents, regions) = build(&input);

    println!("Part 1: {}", regions_that_fit(&presents, &regions));
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEST: &str = include_str!("../resources/input_test_1");

    #[test]
    fn test_part1() {
        let (presents, regions) = build(INPUT_TEST);
        assert_eq!(regions_that_fit(&presents, &regions), 2);
    }
}
