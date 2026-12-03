use std::collections::BTreeSet;

fn main() {
    let input = include_str!("../../input/day3.txt");

    let mut lines = input.lines().peekable();

    let mut rows: Vec<BTreeSet<_>> = vec![];

    let mut cols = vec![BTreeSet::new(); lines.peek().unwrap().len()];

    let mut count = 0;

    for (i, line) in lines.enumerate() {
        let mut row = BTreeSet::new();
        for (j, _) in line
            .as_bytes()
            .into_iter()
            .enumerate()
            .filter(|(_, b)| **b == b'#')
        {
            for &y in &row {
                for &x in &cols[j] {
                    let r: &BTreeSet<_> = &rows[x];
                    if j - y == i - x && r.contains(&y) {
                        count += 1;
                    }
                }
            }

            row.insert(j);
            cols[j].insert(i);
        }
        rows.push(row);
    }

    println!("{count}")
}
