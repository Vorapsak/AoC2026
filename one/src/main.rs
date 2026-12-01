use advent::prelude::*;

#[part_one]
fn part_one(input: List<usize, TermWith<NewLine>>) -> usize {
    let mut counts = vec![0;1000];
    for item in input.iter() {
        counts[*item] += 1;
    }
    let max1 = counts.iter().enumerate().max_by_key(|&(_idx, val)| val).map(|(idx, _val)| idx).unwrap();
    counts[max1] = 0;
    let max2 = counts.iter().enumerate().max_by_key(|&(_idx, val)| val).map(|(idx, _val)| idx).unwrap();
    counts[max2] = 0;
    let max3 = counts.iter().enumerate().max_by_key(|&(_idx, val)| val).map(|(idx, _val)| idx).unwrap();

    max1 * max2 * max3   
}

#[part_two]
fn part_two(input: List<usize, TermWith<NewLine>>) -> usize {
    let mut counts = vec![9999;1000];
    for item in input.iter() {
        if counts[*item] == 9999 { counts[*item] = 0;}
        counts[*item] += 1;
    }
    let max1 = counts.iter().enumerate().min_by_key(|&(_idx, val)| val).map(|(idx, _val)| idx).unwrap();
    counts[max1] = 9999;
    let max2 = counts.iter().enumerate().min_by_key(|&(_idx, val)| val).map(|(idx, _val)| idx).unwrap();
    counts[max2] = 9999;
    let max3 = counts.iter().enumerate().min_by_key(|&(_idx, val)| val).map(|(idx, _val)| idx).unwrap();

    max1 * max2 * max3
}

harness!(part_1: 76923790, part_2: 117046800);