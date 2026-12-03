use std::collections::HashSet;

fn main() {
    let input = include_str!("../../input/day3.txt");
    let ans = solve(input);
    println!("{ans}")
}

fn solve(input: &str) -> usize {
    let mut trees = HashSet::new();

    let mut count = 0;

    for (i, j) in input.lines().enumerate().flat_map(|(i, line)| {
        line.as_bytes()
            .into_iter()
            .enumerate()
            .filter_map(move |(j, &b)| (b == b'#').then_some((i, j)))
    }) {
        for &(x, y) in &trees {
            let dx = i.checked_signed_diff(x).unwrap();
            let dy = j.checked_signed_diff(y).unwrap();

            if i.checked_add_signed(dy)
                .and_then(|x| j.checked_add_signed(-dx).map(|y| (x, y)))
                .is_some_and(|p| trees.contains(&p))
                && x.checked_add_signed(dy)
                    .and_then(|x| y.checked_add_signed(-dx).map(|y| (x, y)))
                    .is_some_and(|p| trees.contains(&p))
            {
                count += 1;
            }
        }

        trees.insert((i, j));
    }
    count
}

#[test]
fn test() {
    assert_eq!(
        6,
        solve(
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
        )
    );
}
