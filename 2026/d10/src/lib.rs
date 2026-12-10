use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

use fxhash::{FxHashMap, FxHashSet};

const D: [[i32; 2]; 4] = [[-1, 0], [1, 0], [0, -1], [0, 1]];

pub fn p1(s: &str) -> u64 {
    parse(s)
        .into_iter()
        .map(|(empty, starts, ends)| {
            let mut res = 0;
            for (c, v) in bfs(&empty, &starts) {
                if ends.contains(&c) {
                    res += v
                }
            }
            res
        })
        .product()
}

pub fn p2(s: &str) -> u64 {
    let mut res = 1;
    for (empty, starts, ends) in parse(s) {
        let dists = bfs(&empty, &ends);
        let mut seen = FxHashMap::default();
        seen.insert(starts.to_vec(), 0);
        let mut heap =
            BinaryHeap::from([(Reverse((find_max(&starts, &dists), 0)), starts.to_vec())]);
        while let Some((Reverse((max_step, step)), node)) = heap.pop() {
            if max_step == step {
                res *= max_step;
                dbg!(max_step);
                break;
            }
            if seen[&node] < step {
                continue;
            }
            for [dr, dc] in D {
                let next: Vec<_> = node
                    .iter()
                    .map(|&[r, c]| {
                        let v = [r + dr, c + dc];
                        if empty.contains(&v) { v } else { [r, c] }
                    })
                    .collect();
                if seen.get(&next).is_none_or(|&v| v > 1 + step) {
                    seen.insert(next.clone(), 1 + step);
                    let temp = find_max(&next, &dists);
                    heap.push((Reverse((1 + step + temp, 1 + step)), next));
                }
            }
        }
    }
    res
}

fn find_max(pos: &[[i32; 2]], dists: &FxHashMap<[i32; 2], u64>) -> u64 {
    pos.iter()
        .flat_map(|p| dists.get(p).copied())
        .max()
        .unwrap()
}

fn bfs(empty: &FxHashSet<[i32; 2]>, starts: &[[i32; 2]]) -> FxHashMap<[i32; 2], u64> {
    let mut seen = FxHashMap::default();
    let mut queue = VecDeque::new();
    for &s in starts {
        seen.insert(s, 0);
        queue.push_back((s, 0));
    }
    while let Some(([r, c], step)) = queue.pop_front() {
        for [dr, dc] in D {
            let nr = r + dr;
            let nc = c + dc;
            if empty.contains(&[nr, nc]) && !seen.contains_key(&[nr, nc]) {
                seen.insert([nr, nc], 1 + step);
                queue.push_back(([nr, nc], 1 + step));
            }
        }
    }
    seen
}

fn parse(s: &str) -> Vec<(FxHashSet<[i32; 2]>, Vec<[i32; 2]>, Vec<[i32; 2]>)> {
    let mut res = vec![];
    let mut curr = vec![];
    for line in s.lines() {
        let line = line.trim();
        if line.is_empty() {
            res.push(parse_sec(curr));
            curr = vec![];
        } else {
            curr.push(line);
        }
    }
    if !curr.is_empty() {
        res.push(parse_sec(curr));
    }
    res
}

fn parse_sec(curr: Vec<&str>) -> (FxHashSet<[i32; 2]>, Vec<[i32; 2]>, Vec<[i32; 2]>) {
    let mut empty = FxHashSet::default();
    let mut starts = vec![];
    let mut ends = vec![];
    for (r, line) in curr.iter().enumerate() {
        for (c, b) in line.bytes().enumerate() {
            let curr = [r as i32, c as i32];
            if b != b'#' {
                empty.insert(curr);
            }
            match b {
                b'@' => starts.push(curr),
                b'S' => ends.push(curr),

                _ => (),
            }
        }
    }
    (empty, starts, ends)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"###################
    #@#...#@....#@....#
    #.#.#.#.###.#.#####
    #...#.#.#.#.#.#...#
    #.#####.#.#.#.#.#.#
    #....S#...#S#...#S#
    ###################

    #########################
    #@..#.#@....#@..#.#@....#
    #.###.#.#####.#.#.#####.#
    #.....#.#...#.#.#.#.#...#
    #####.#.#.###.###.#.#.###
    #....S#....S#....S#....S#
    #########################

    #########################
    #@..#...#@....#.#@......#
    #.#.#.#.#.#####.#.#.#####
    #.#...#.#.#.....#.#.....#
    #.#######.#.###.#.#####.#
    #...#...#.#...#.#.#...#.#
    #.#.#.###.###.#.#.###.#.#
    #.#....S#.....#S#...#..S#
    #########################"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1(T), 48384);
        assert_eq!(p1(I), 34637611008);

        assert_eq!(p2(T), 21 * 16 * 34);
        assert_eq!(p2(I), 635796000);
    }
}
