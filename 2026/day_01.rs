use std::collections::HashMap;

fn solve(it: &[impl AsRef<str>]) -> (u64, u64) {
    let mut count = HashMap::<u64, u64>::new();

    for line in it {
        let n: u64 = line.as_ref().parse().unwrap();
        *count.entry(n).or_default() += 1;
    }

    let mut count: Vec<_> = count.into_iter().collect();

    count.sort_by_key(|(_, freq)| *freq);
    let pt1 = count.iter().rev().take(3).map(|(k, _)| k).product();
    let pt2 = count.iter().take(3).map(|(k, _)| k).product();
    (pt1, pt2)
}

fn main() {
    let input: Vec<_> = aoc::get_input_file_lines().collect();
    aoc::run(|| solve(&input));
}

#[cfg(test)]
mod test {

    #[test]
    fn example() {
    let (part1, part2) = super::solve(&"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76".lines().collect::<Vec<_>>());
        assert_eq!(part1, 186276);
        assert_eq!(part2, 193050);
    }
}
