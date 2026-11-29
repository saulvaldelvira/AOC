use core::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use itertools::Itertools;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Element {
    Microchip(char),
    Generator(char),
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Floor {
    contents: Vec<Element>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct State {
    floors: [Floor; 4],
    current: usize,
    elevator: Vec<Element>,
    steps: usize,
    prev: Option<Box<State>>,
}

impl State {
    fn valid(&self) -> bool {
        let len = self.elevator.len();
        if len == 0 { return false }
        let all = self.elevator.iter().chain(self.floors[self.current].contents.iter());
        let chips = all.clone().filter_map(|c| match c {
                    Element::Microchip(c) => Some(c),
                    _ => None
                });

        for c in chips {
            let malicious_gen = all.clone().find(|f| {
                match f {
                    Element::Microchip(_) => false,
                    Element::Generator(g) => g != c,
                }
            }).is_some();
            if !malicious_gen { continue }
            if !self.elevator.contains(&Element::Generator(*c))
                && !self.floors[self.current].contents.contains(&Element::Generator(*c))
            {
                return false
            }
        }

        true
    }
    fn expand(&self) -> Vec<State> {
        let mut nexts = Vec::new();
        let curr = &self.floors[self.current];

        let mut possible = curr.contents.clone();
        possible.extend_from_slice(&self.elevator);

        let sort = |mut s: State| -> State {
            for line in s.floors.iter_mut() {
                line.contents.sort();
            }
            s.elevator.sort();
            s
        };

        let mut try_comb = |next: State| {
            let left = self.current.checked_sub(1);
            let right = (self.current < 3).then_some(self.current + 1);
            for i in [left, right].into_iter().flatten() {
                let mut n = next.clone();
                n.current = i;
                n.steps += 1;
                if n.valid() {
                    n.prev = Some(next.clone().into());
                    nexts.push(sort(n));
                }
            }
        };

        for a in 0..possible.len() {
            let mut next = self.clone();
            next.elevator = vec![possible[a].clone()];
            next.floors[next.current].contents.clear();
            for (i, p) in possible.iter().enumerate() {
                if i != a {
                    next.floors[next.current].contents.push(p.clone());
                }
            }
            try_comb(next);
        }
        for [a, b] in (0..possible.len()).array_combinations::<2>() {
            let mut next = self.clone();
            next.elevator = vec![possible[a].clone(), possible[b].clone()];
            next.floors[next.current].contents.clear();
            for (i, p) in possible.iter().enumerate() {
                if i != a && i != b {
                    next.floors[next.current].contents.push(p.clone());
                }
            }
            try_comb(next);
        }

        nexts
    }

    fn h(&self) -> usize {
        let mut sum = self.elevator.len() * (3 - self.current);
        for (i, floor) in self.floors.iter().enumerate() {
            let len = floor.contents.len();
            sum += len * (3 - i);
        }
        sum
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.steps + self.h()).cmp(&(other.steps + other.h()))
    }
}

fn parse(lines: &[impl AsRef<str>]) -> State {
    let mut state = State {
        floors: [const { Floor { contents: Vec::new() }}; 4],
        current: 0,
        elevator: vec![],
        steps: 0,
        prev: None,
    };
    for l in lines.iter().map(AsRef::as_ref) {
        let l = l.strip_prefix("The ").unwrap();
        let (floor, list) = l.split_once(" ").unwrap();
        let list = list.strip_prefix("floor contains").unwrap();
        let floor = match floor {
            "first" => 0,
            "second" => 1,
            "third" => 2,
            "fourth" => 3,
            _ => unreachable!()
        };
        let floor = &mut state.floors[floor];
        if list.starts_with(" nothing") { continue }
        for elem in list.split(" a ") {
            if elem.is_empty() { continue }
            let ty = elem.chars().next().unwrap().to_ascii_uppercase();
            let kind = elem.split(" ").nth(1).unwrap();
            let elem = if kind.starts_with("generator") {
                Element::Generator(ty)
            } else if kind.starts_with("microchip") {
                Element::Microchip(ty)
            } else {
                    unreachable!("{kind}");
            };
            floor.contents.push(elem);
        }

    }
    state
}

fn draw(s: &State) {
    for (i, f) in s.floors.iter().rev().enumerate() {
        print!("F{}: ", 4 - i);
        let mut len = f.contents.len();
        if (3 - i) == s.current {
            len += s.elevator.len();
            print!("  E ");
        } else {
            print!("  . ");

        }
        let elems = if (3 - i) == s.current {
            f.contents.iter().chain(&s.elevator[..])
        } else {
            f.contents.iter().chain(&[])
        };
        for elem in elems {
            match elem {
                Element::Microchip(id) => print!(" {id}M "),
                Element::Generator(id) => print!(" {id}G "),
            }
        }
        for _ in len..5 {
            print!("  . ");
        }
        println!();
    }
    println!("(Steps = {} ; h = {}; TOTAL = {})\n", s.steps, s.h(), s.steps + s.h());
}

fn print_rec(mut state: State) {
    let mut path = Vec::<State>::new();
    path.push(state.clone());
    while let Some(s) = state.prev {
        path.push(*s.clone());
        state = *s;
    }
    path.sort_by_key(|s| s.steps);
    for p in path {
        draw(&p);
    }
}

fn solve(s: State) -> State {
    let mut queue = BinaryHeap::new();
    queue.push(Reverse(s));


    #[derive(Eq, PartialEq, PartialOrd, Ord, Hash)]
    struct StateHash {
        floors: [Floor; 4],
        current: usize,
        elevator: Vec<Element>,
    }
    let mut map = HashMap::new();

    while let Some(Reverse(mut s)) = queue.pop() {
        /* draw(&s); */
        if s.floors[0..=2].iter().all(|f| f.contents.is_empty()) {
            s.steps += 3 - s.current;
            print_rec(s.clone());
            return s
        }

        for exp in s.expand() {
            let State { floors, current, elevator, steps, .. } = exp.clone();
            let state = StateHash { floors, current, elevator };
            if let Some(found) = map.get(&state) && *found <= steps {
                continue
            }
            map.insert(state, steps);
            queue.push(Reverse(exp));
        }
    }

    unreachable!()
}

pub fn main() {
    let input: Vec<_> = aoc::get_input_file_lines().collect();
    let state = parse(&input);
    aoc::run(|| {
        (solve(state).steps, 0)
    });

}

#[cfg(test)]
mod test {
    use crate::{parse, solve};

    #[test]
    fn test() {
        let parse = parse(&"\
The first floor contains a hydrogen-compatible microchip and a lithium-compatible microchip.
The second floor contains a hydrogen generator.
The third floor contains a lithium generator.
The fourth floor contains nothing relevant.".lines().collect::<Vec<_>>());
        let sol = solve(parse);
        assert_eq!(sol.steps, 11);
    }
}
