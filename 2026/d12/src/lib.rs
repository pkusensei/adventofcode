use std::collections::VecDeque;

use fxhash::{FxHashMap, FxHashSet};

pub fn p1(s: &str) -> u64 {
    dbg!(parse(s));
    todo!()
}

fn parse(s: &str) -> Vec<Room> {
    let mut prev = "";
    let mut curr = vec![];
    let mut res = vec![];
    for line in s.trim().lines() {
        let line = line.trim();
        if line.is_empty() && prev.is_empty() {
            curr.pop();
            res.push(parse_room(&curr));
            curr.clear();
        } else {
            curr.push(line);
        }
        prev = line;
    }
    res
}

fn parse_room(lines: &[&str]) -> Room {
    let name = lines[0].as_bytes()[6];
    let mut recur = vec![];
    let mut recur_filled = false;
    let mut r = 0;
    let mut open = FxHashSet::default();
    for line in lines[2..].iter() {
        if line.is_empty() {
            recur_filled = true;
            continue;
        }
        if !recur_filled {
            recur.push(line.as_bytes().to_vec());
        } else if !line.is_empty() {
            for (c, b) in line.bytes().enumerate() {
                if b == b'.' {
                    open.insert([r, c as i64]);
                }
            }
            r += 1;
        }
    }
    let mut dists = FxHashMap::default();
    for start in get_starts(r) {
        dists.insert(start, bfs(&open, r, start));
    }
    Room { name, recur, dists }
}

//   \ 0 /
//   3 @ 1
//   / 2 \

type Coord = [i64; 2];
const D: [Coord; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

#[derive(Debug, Clone)]
struct Room {
    name: u8,
    recur: Vec<Vec<u8>>,
    dists: FxHashMap<Coord, FxHashMap<Coord, u64>>,
}

fn bfs(open: &FxHashSet<Coord>, n: i64, start: [i64; 2]) -> FxHashMap<Coord, u64> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut seen = FxHashSet::default();
    seen.insert(start);
    let mut res = FxHashMap::default();
    while let Some(([r, c], step)) = queue.pop_front() {
        if [r, c] != start && (r == 0 || r == n - 1) || (c == 0 || c == n - 1) {
            res.insert([r, c], step);
            continue;
        }
        for [dr, dc] in D {
            let nr = r + dr;
            let nc = c + dc;
            if open.contains(&[nr, nc]) && seen.insert([nr, nc]) {
                queue.push_back(([nr, nc], 1 + step));
            }
        }
    }
    res
}

const fn get_starts(n: i64) -> [Coord; 4] {
    [[0, n / 2], [n / 2, n - 1], [n - 1, n / 2], [0, n / 2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1(T), 19472200);
        assert_eq!(p1(I), 19472200);
    }
}
