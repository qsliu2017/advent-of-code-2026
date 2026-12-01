use std::{cmp::Reverse, collections::{BinaryHeap, HashMap}};

fn main() {
    let input = include_str!("../../input/day1.txt");
    let mut heap = input
        .lines()
        .map(|l| l.parse::<usize>().unwrap())
        .fold(HashMap::new(), |mut num_count, num| {
            num_count
                .entry(num)
                .and_modify(|cnt| *cnt += 1)
                .or_insert(1);
            num_count
        })
        .iter()
        .map(|(&num, &count)| (Reverse(count), num))
        .collect::<BinaryHeap<_>>();
    let ans = std::iter::from_fn(|| heap.pop())
        .take(3)
        .map(|(_, num)| num)
        .product::<usize>();
    println!("{ans}");
}
