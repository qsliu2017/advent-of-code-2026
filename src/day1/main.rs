use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

fn main() {
    let input = include_str!("../../input/day1.txt");
    let k = 3;
    let ans = input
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
        .fold(
            BinaryHeap::with_capacity(k + 1),
            |mut heap, (&num, &count)| {
                heap.push((Reverse(count), num));
                if heap.len() > k {
                    heap.pop();
                }
                heap
            },
        )
        .into_iter()
        .map(|(_, num)| num)
        .product::<usize>();
    println!("{ans}");
}
