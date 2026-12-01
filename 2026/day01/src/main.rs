use std::{
    collections::HashMap,
    io::{self, Read},
};

fn build(input: &str) -> Vec<u64> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn most_common_ids_product(ids: &[u64]) -> u64 {
    let mut occ_cnt = HashMap::<u64, usize>::new();
    // Count occurences.
    for id in ids {
        occ_cnt
            .entry(*id)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }
    // Sort occurences.
    let mut occ_list: Vec<(usize, u64)> = occ_cnt.iter().map(|(id, cnt)| (*cnt, *id)).collect();
    occ_list.sort_by_key(|v| v.0);

    assert!(occ_list.len() >= 3);
    occ_list[occ_list.len() - 3].1 * occ_list[occ_list.len() - 2].1 * occ_list[occ_list.len() - 1].1
}

fn part2(ids: &[u64]) -> i64 {
    0
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let input_parsed = build(&input);

    println!("Part 1: {}", most_common_ids_product(&input_parsed));
    println!("Part 2: {}", part2(&input_parsed));
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT_TEST: &str = include_str!("../resources/input_test_1");

    #[test]
    fn test_part1() {
        assert_eq!(most_common_ids_product(&build(INPUT_TEST)), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&build(INPUT_TEST)), 0);
    }
}
