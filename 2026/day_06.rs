use std::collections::HashMap;
use std::collections::vec_deque::VecDeque;

#[derive(Default)]
struct Node {
    adjs: Vec<usize>,
}

fn distances(map: &HashMap<usize, Node>, id: usize) -> HashMap<usize, f32> {
    let mut dists = HashMap::new();
    dists.insert(id, 0.0);

    let mut deque = VecDeque::from([id]);

    while let Some(curr) = deque.pop_front() {
        for adj in &map.get(&curr).unwrap().adjs {
            if !dists.contains_key(adj) {
                let currd = *dists.get(&curr).unwrap();
                let target = dists.entry(*adj).or_insert(f32::INFINITY);
                *target = currd + 1.0;
                deque.push_back(*adj);
            }
        }
    }

    dists
}

fn eccentricity(map: &HashMap<usize, Node>, id: usize) -> f32 {
    *distances(map, id).values().max_by(|a, b| a.partial_cmp(b).unwrap()).unwrap()
}

fn solve(input: &[impl AsRef<str>]) -> (usize, usize) {

    let mut nodes = HashMap::<usize, Node>::new();

    for line in input.iter().map(AsRef::as_ref) {
        let (id, list) = line.split_once('-').unwrap();
        let id = id.parse::<usize>().unwrap();
        for dst in list.split(',') {
            let src = nodes.entry(id).or_default();
            let dst = dst.parse::<usize>().unwrap();
            src.adjs.push(dst);
            let dst = nodes.entry(dst).or_default();
            dst.adjs.push(id);
        }
    }

    let ecc: Vec<_> = nodes.keys().map(|n| (*n, eccentricity(&nodes, *n))).collect();
    let pt1 = ecc.iter().min_by(|a, b| a.1.partial_cmp(&b.1)
                     .unwrap())
                     .unwrap().0;

    (pt1, 0)
}

fn main() {
    let input: Vec<_> = aoc::get_input_file_lines().collect();
    aoc::run(|| solve(&input));
}

#[cfg(test)]
mod test {
    use crate::solve;


    #[test]
    fn test() {
        let (pt1, _pt2) = solve("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3".lines().collect::<Vec<_>>().as_slice());
        assert_eq!(pt1, 6);
    }
}
