use std::collections::HashMap;

fn main() {
    let input = concat!("r", include_str!("../../input/day2.txt"));

    let byte_to_pos = "roygbv"
        .as_bytes()
        .into_iter()
        .enumerate()
        .map(|(i, ch)| (ch, i))
        .collect::<HashMap<_, _>>();

    let ans = input
        .trim()
        .as_bytes()
        .array_windows::<2>()
        .map(|[a, b]| {
            let i = byte_to_pos.get(a).unwrap();
            let j = byte_to_pos.get(b).unwrap();

            if j > i { j - i } else { j + 6 - i }
        })
        .sum::<usize>();

    println!("{ans}");
}
