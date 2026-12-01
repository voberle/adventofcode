use std::{
    collections::HashMap,
    io::{self, Read},
};

fn build(input: &str) -> Vec<u64> {
    input.lines().map(|line| line.parse().unwrap()).collect()
}

fn occurences_counts(ids: &[u64]) -> Vec<(usize, u64)> {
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

    occ_list
}

fn most_common_ids_product(ids: &[u64]) -> u64 {
    let occ_list = occurences_counts(ids);
    occ_list[occ_list.len() - 3].1 * occ_list[occ_list.len() - 2].1 * occ_list[occ_list.len() - 1].1
}

fn least_common_ids_product(ids: &[u64]) -> u64 {
    let occ_list = occurences_counts(ids);
    occ_list[0].1 * occ_list[1].1 * occ_list[2].1
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let input_parsed = build(&input);

    println!("Part 1: {}", most_common_ids_product(&input_parsed));
    println!("Part 2: {}", least_common_ids_product(&input_parsed));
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
        assert_eq!(least_common_ids_product(&build(INPUT_TEST)), 193050);
    }
}
