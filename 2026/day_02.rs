use core::cmp::Reverse;
use std::collections::HashMap;

fn distances() -> HashMap<char, Vec<(char, u8)>> {
    let mut dists = HashMap::new();

    for a in "roygbv".chars() {
        let path = "roygbv".chars().cycle().skip_while(|c| *c != a).skip(1);

        let dists_a: &mut Vec<(char, u8)> = dists.entry(a).or_default();

        for b in "roygbv".chars() {
            let mut path = path.clone();
            let mut n: u8 = 0;
            loop {
                let curr = path.next().unwrap();
                n += 1;
                if curr == b { break }
            }
            dists_a.push((b, n));

        }

        dists_a.sort_by_key(|(_, d)| Reverse(*d));
    }

    dists
}

fn solve(program: &str) -> (u64, u64) {
    let dists = distances();

    /* ========= Part 1 ==========*/
    let mut curr = 'r';
    let mut pt1: u64 = 0;
    for inst in program.trim().chars() {
        let d = dists.get(&curr).unwrap();
        let n = d.iter().find(|(c, _)| *c == inst).map(|(_, d)| d).unwrap();
        pt1 += *n as u64;
        curr = inst;
    }

    /* ========= Part 2 ==========*/
    let mut freq = HashMap::<char, u32>::new();
    for c in program.trim().chars() {
        *freq.entry(c).or_default() += 1;
    }

    let mut pt2: u64 = 0;
    let mut curr = 'r';
    for _ in 0..program.len() {
        let d = dists.get(&curr).unwrap();
        for (k, d) in d {
            let amount = freq.entry(*k).or_default();
            if *amount > 0 {
                *amount -= 1;
                pt2 += *d as u64;
                curr = *k;
                break
            }
        }
    }


    (pt1, pt2)
}

fn main() {
    let input = aoc::get_input_string();
    aoc::run(|| solve(&input));
}

#[cfg(test)]
mod test {

    #[test]
    fn example() {
        for (s, c) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(super::solve(s).0, c);
        }

        for (s, c) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(super::solve(s).1, c);
        }
    }
}
