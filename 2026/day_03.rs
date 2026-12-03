use std::collections::HashSet;

fn solve(program: &[Vec<bool>]) -> (u64, u64) {
    let n_rows = program.len();
    let n_cols = program[0].len();

    let mut pt1 = 0;
    let mut pt2 = 0;

    let true_points: HashSet<_> = program.iter().enumerate().flat_map(|(y, row_elems)|{
        row_elems.iter().enumerate().filter_map(move |(x, is_tree)| {
            is_tree.then_some((x as i32, y as i32))
        })
    }).collect();

    for (x, y) in &true_points {
        let row = *y as usize;
        let col = *x as usize;
        let min = (n_rows - row).min(n_cols - col);
        for len in 1..min {
            let is_square = program[row][col + len]
                && program[row + len][col]
                && program[row + len][col + len];

            if is_square {
                pt1 += 1;
            }
        }
        for (x2, y2) in &true_points {
            if (x, y) <= (x2, y2) { continue }

            let a = x2 - x;
            let b = y2 - y;

            for (a, b) in [(-b, a), (b, -a)] {
                let p3 = (x2 + a, y2 + b);
                let p4 = (x + a, y + b);

                if true_points.contains(&p3) && true_points.contains(&p4) {
                    pt2 += 1;
                }
            }

        }
    }

    pt2 /= 4;
    (pt1, pt2)
}

fn main() {
    let input: Vec<_> = aoc::get_input_file_lines()
        .map(|l| {
            l.chars().map(|c| c == '#').collect()
        })
        .collect();
    aoc::run(|| solve(&input));
}

#[cfg(test)]
mod test {
    use crate::solve;

    #[test]
    fn pt1() {
        let inputs = &[
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#..#\n.....\n.....\n.#..#\n.....", 1),
            (".....\n.....\n.##..\n.##..\n.....",1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n",1),
            ("#..#\n.##.\n.##.\n#..#",2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#",2),
            ("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",2),
            (".##..\n.##.#\n.....\n#.##.\n..##.",2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n",5),
            ("#####\n#####\n#####\n#####\n#####",30)
        ];

        for (src, n) in inputs {
        let input: Vec<_> = src.lines()
            .map(|l| {
                l.chars().map(|c| c == '#').collect()
            })
            .collect();
            assert_eq!(solve(&input).0, *n);
        }
    }

    #[test]
    fn pt2() {
        let inputs = &[
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1),
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 6),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            ("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196),
        ];

        for (src, n) in inputs {
        let input: Vec<_> = src.lines()
            .map(|l| {
                l.chars().map(|c| c == '#').collect()
            })
            .collect();
            assert_eq!(solve(&input).1, *n, "Expected {n} on \n{src}");
        }
    }
}
