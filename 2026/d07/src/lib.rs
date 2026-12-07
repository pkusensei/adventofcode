use std::collections::VecDeque;

use fxhash::FxHashMap;
use itertools::Itertools;

pub fn p1(s: &str) -> [i32; 2] {
    let (nodes, mut degs, adj, ids) = parse(s);
    let n = nodes.len();
    let mut coords = vec![[0; 2]; n];
    let mut queue: VecDeque<_> = degs
        .iter()
        .enumerate()
        .filter_map(|(i, &d)| if d == 0 { Some(i) } else { None })
        .collect();
    while let Some(node) = queue.pop_front() {
        match nodes[node] {
            Node::At(_, c) => {
                coords[node] = c;
            }
            Node::From(_, [dx, dy], from) => {
                let x = coords[from][0] + dx;
                let y = coords[from][1] + dy;
                coords[node] = [x, y];
            }
            Node::Between(_, [a, b]) => {
                let c = [0, 1].map(|i| (coords[a][i] + coords[b][i]) / 2);
                coords[node] = c;
            }
            _ => (),
        }
        for &next in &adj[node] {
            degs[next] -= 1;
            if degs[next] == 0 {
                queue.push_back(next);
            }
        }
    }
    coords[ids["SHOVEL"]]
}

fn parse(s: &str) -> (Vec<Node>, Vec<i32>, Vec<Vec<usize>>, FxHashMap<&str, usize>) {
    let mut ids = FxHashMap::default();
    let mut degs = FxHashMap::default();
    let mut nodes = FxHashMap::default();
    let mut adj = FxHashMap::default();
    for line in s.lines() {
        let segs = line.trim().split_ascii_whitespace().collect_vec();
        let _n = ids.len();
        let id = *ids.entry(segs[0]).or_insert(_n);
        let node = match segs.len() {
            4 => {
                let (a, b) = segs[3].split_once(',').unwrap();
                degs.insert(id, 0);
                Node::At(id, [a.parse().unwrap(), b.parse().unwrap()])
            }
            5 => {
                let (a, b) = segs[2].split_once(',').unwrap();
                let _n = ids.len();
                let from = *ids.entry(segs[4]).or_insert(_n);
                *degs.entry(id).or_insert(0) += 1;
                adj.entry(from).or_insert(vec![]).push(id);
                Node::From(id, [a.parse().unwrap(), b.parse().unwrap()], from)
            }
            6 => {
                let _n = ids.len();
                let from1 = *ids.entry(segs[3]).or_insert(_n);
                adj.entry(from1).or_insert(vec![]).push(id);
                let _n = ids.len();
                let from2 = *ids.entry(segs[5]).or_insert(_n);
                adj.entry(from2).or_insert(vec![]).push(id);
                *degs.entry(id).or_insert(0) += 2;
                Node::Between(id, [from1, from2])
            }
            _ => unreachable!(),
        };
        nodes.insert(id, node);
    }
    let n = ids.len();
    let nodes = {
        let mut v = vec![Node::Empty; n];
        for (i, node) in nodes {
            v[i] = node;
        }
        v
    };
    let degs = {
        let mut v = vec![0; n];
        for (i, f) in degs {
            v[i] = f;
        }
        v
    };
    let adj = {
        let mut v = vec![vec![]; n];
        for (i, val) in adj {
            v[i] = val;
        }
        v
    };
    (nodes, degs, adj, ids)
}

#[derive(Debug, Clone, Copy)]
enum Node {
    At(usize, [i32; 2]),
    From(usize, [i32; 2], usize),
    Between(usize, [usize; 2]),
    Empty,
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"A is at 10606,13707
    B is +17,-161 from A
    C is -91,+60 from D
    E is at 10379,13888
    G is +0,-0 from H
    SHOVEL is between F and C
    F is at 9960,13817
    D is between E and B"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1(T), [10185, 13797]);
        assert_eq!(p1(I), [14770, 18422]);
    }
}
