use std::collections::VecDeque;

use fxhash::{FxHashMap, FxHashSet};
use itertools::Itertools;

pub fn solve(s: &str, input: bool) -> [i32; 3] {
    let coords = if input {
        [[47, 30], [29, 59], [56, 35]]
    } else {
        [[11, 20], [10, 22], [12, 20]]
    };
    let x = if input { 2026 } else { 7 };

    let (adj, degs) = parse(s);
    let corners = degs
        .iter()
        .filter_map(|(&node, &d)| if d == 2 { Some(node) } else { None })
        .collect_vec();
    let n = adj.len();
    let len = n.isqrt();
    let (grid, map) = build(&adj, corners[0]);

    let mut grid_coords = [1, 2, 3, x].map(|i| map[&i].map(|v| v as i32));
    let c_delta = find_delta(&coords);
    while find_delta(&grid_coords[..3]) != c_delta {
        let mirror = grid_coords.map(|[r, c]| [len as i32 - 1 - r, c]);
        if find_delta(&mirror[..3]) == c_delta {
            grid_coords = mirror;
            break;
        }
        for v in grid_coords.iter_mut() {
            *v = [v[1], len as i32 - 1 - v[0]];
        }
    }
    let p1 = grid[len / 2][len / 2];
    let dx = [0, 1].map(|i| grid_coords[3][i] - grid_coords[0][i]);
    let [rx, cx] = [0, 1].map(|i| coords[0][i] + dx[i]);
    [p1, rx, cx]
}

fn find_delta(coords: &[[i32; 2]]) -> [[i32; 2]; 3] {
    let f = |a: usize, b: usize| [coords[a][0] - coords[b][0], coords[a][1] - coords[b][1]];
    [f(0, 1), f(0, 2), f(1, 2)]
}

fn build(
    adj: &FxHashMap<i32, FxHashSet<i32>>,
    start: i32,
) -> (Vec<Vec<i32>>, FxHashMap<i32, [usize; 2]>) {
    let n = adj.len();
    let len = n.isqrt();
    let mut grid = vec![vec![0; len]; len];
    grid[0][0] = start;
    let mut map = FxHashMap::default();
    map.insert(start, [0, 0]);
    let mut queue = VecDeque::from([(0, 0, start)]);
    let mut same_row = true;
    while let Some((r, c, node)) = queue.pop_front() {
        for &next in &adj[&node] {
            if !map.contains_key(&next) && adj[&next].len() <= 3 {
                let [nr, nc] = if same_row { [r, 1 + c] } else { [1 + r, c] };
                same_row = !same_row;
                grid[nr][nc] = next;
                map.insert(next, [nr, nc]);
                if adj[&next].len() == 3 {
                    queue.push_back((nr, nc, next));
                }
            }
        }
    }
    for r in 0..len - 1 {
        'out: for c in 1..len {
            let light = grid[r][c];
            for &next in &adj[&light] {
                if !map.contains_key(&next) {
                    grid[1 + r][c] = next;
                    map.insert(next, [1 + r, c]);
                    continue 'out;
                }
            }
        }
    }
    (grid, map)
}

fn parse(s: &str) -> (FxHashMap<i32, FxHashSet<i32>>, FxHashMap<i32, u32>) {
    let mut adj = FxHashMap::default();
    let mut degs = FxHashMap::default();
    for s in s.lines() {
        let Some((left, right)) = s.trim().split_once('-') else {
            continue;
        };
        let left = left.parse().unwrap();
        for right in right.split(',').map(|v| v.parse().unwrap()) {
            adj.entry(left)
                .or_insert(FxHashSet::default())
                .insert(right);
            adj.entry(right)
                .or_insert(FxHashSet::default())
                .insert(left);
            *degs.entry(left).or_insert(0) += 1;
            *degs.entry(right).or_insert(0) += 1;
        }
    }
    (adj, degs)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"7-8
    6-9,8
    1-4,6
    5-7,6,2
    9-2,4
    3-1
    8-3"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(solve(T, false), [6, 12, 22]);
        assert_eq!(solve(I, true), [1347, 33, 41]);
    }
}
