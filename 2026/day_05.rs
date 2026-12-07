use core::fmt::Write;
use std::collections::HashSet;
use aoc::num_digits;

#[derive(Debug)]
enum Button {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(char, char),
    Oct,
    Bksp
}

impl Button {
    fn apply(&self, out: &mut String) {

        /* eprint!("{out} =({self:?})=> "); */

        match self {
            Button::Append(n) => {
                if out == "0" { out.clear(); }
                write!(out, "{n}")
            }
            Button::Mul(n) => {
                let curr: u64 = out.parse().unwrap();
                out.clear();
                write!(out, "{}", curr * n)
            }
            Button::Div(n) => {
                let curr: u64 = out.parse().unwrap();
                out.clear();
                write!(out, "{}", curr / n)
            }
            Button::Replace(a, b) => {
                *out = out.replace(*a, str::from_utf8(&[*b as u8]).unwrap());
                Ok(())
            }
            Button::Oct => {
                let curr: u64 = out.parse().unwrap();
                *out = format!("{curr:o}");
                Ok(())
            }
            Button::Bksp => {
                out.pop();
                if out.is_empty() { out.push('0'); }
                Ok(())
            }
        }
        .unwrap();
        /* eprintln!("{out}") */
    }
}

fn parse(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    for b in input.split_whitespace() {
        let b = b.strip_prefix('[').unwrap().strip_suffix(']').unwrap();

        let b = match b {
            "oct" => Button::Oct,
            "bksp" => Button::Bksp,
            b => {
                if let Some((a, b)) = b.split_once("->") {
                    Button::Replace(a.chars().next().unwrap(), b.chars().next().unwrap())
                } else if let Some(n) = b.strip_prefix('*') {
                    Button::Mul(n.parse().unwrap())
                } else if let Some(n) = b.strip_prefix('/') {
                    Button::Div(n.parse().unwrap())
                } else {
                    Button::Append(b.parse().unwrap())
                }

            }
        };
        buttons.push(b);
    }
    buttons
}

fn find_numbers_pt1(
    buttons: &[Button],
    n: &str,
    nums: &mut HashSet<u64>,
    depth: usize,
    max_depth: usize,
) {
    if depth == max_depth { return }

    for button in buttons {
        let mut n = n.to_string();
        button.apply(&mut n);
        nums.insert(n.parse().unwrap());
        find_numbers_pt1(buttons, &n, nums, depth + 1, max_depth);
    }

}

fn find_numbers_pt2(
    buttons: &[Button],
    n: &str,
    nums: &mut HashSet<u64>,
) {
    for button in buttons {
        let mut n = n.to_string();
        button.apply(&mut n);
        let nn: u64 = n.parse().unwrap();
        if num_digits!(nn) <= 4 && nums.insert(nn) {
            find_numbers_pt2(buttons, &n, nums);
        }
    }
}

fn solve(input: &str) -> (u64, u64) {
    let buttons = parse(input);

    let mut nums = HashSet::<u64>::new();

    find_numbers_pt1(&buttons, "0", &mut nums, 0, 3);
    let pt1 = nums.iter().sum();
    nums.clear();

    find_numbers_pt2(&buttons, "0", &mut nums);
    let pt2 = nums.iter().sum();

    (pt1, pt2)
}

fn main() {
    let input = aoc::get_input_string();
    aoc::run(|| solve(&input));
}

#[cfg(test)]
mod test {
    use crate::solve;


    #[test]
    fn test() {
        let (pt1, pt2) = solve("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(pt1, 4268);
        assert_eq!(pt2, 35332647);
    }
}
