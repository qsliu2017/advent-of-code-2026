use std::{collections::HashMap, iter};

fn main() {
    let input = concat!("r", include_str!("../../input/day2.txt"));

    const ORDER: &str = "roygbv";

    let byte_to_index = ORDER
        .as_bytes()
        .into_iter()
        .enumerate()
        .map(|(i, b)| (b, i))
        .collect::<HashMap<_, _>>();

    let byte_count =
        input
            .trim()
            .as_bytes()
            .iter()
            .fold([0usize; ORDER.len()], |mut byte_count, b| {
                byte_count[byte_to_index[b]] += 1;
                byte_count
            });

    let ans = byte_count
        .iter()
        .map(|&c| c.saturating_sub(1) * 6)
        .sum::<usize>()
        + byte_count
            .iter()
            .enumerate()
            .filter_map(|(i, &c)| (c > 0).then_some(i))
            .chain(iter::once(ORDER.len()) /* r */)
            .collect::<Vec<_>>()
            .array_windows::<2>()
            .skip(1)
            .map(|&[i, j]| i + ORDER.len() - j)
            .sum::<usize>();

    println!("{ans}");
}
