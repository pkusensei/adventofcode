use fxhash::FxHashSet;
use itertools::Itertools;

pub fn solve(s: &str) -> [u64; 2] {
    let s = parse(s).collect_vec();
    let mut set = FxHashSet::default();
    dfs1(&s, 0, 0, &mut set);
    let p1 = set.drain().sum();
    dfs2(&s, 0, &mut set);
    let p2 = set.iter().sum();
    [p1, p2]
}

fn dfs1(s: &[&str], depth: i32, curr: u64, set: &mut FxHashSet<u64>) {
    set.insert(curr);
    if depth >= 3 {
        return;
    }
    for &op in s {
        let val = f(curr, op);
        dfs1(s, 1 + depth, val, set);
    }
}

fn dfs2(s: &[&str], curr: u64, set: &mut FxHashSet<u64>) {
    if curr >= 10_000 || !set.insert(curr) {
        return;
    }
    for &op in s {
        let val = f(curr, op);
        dfs2(s, val, set);
    }
}

fn f(curr: u64, op: &str) -> u64 {
    let val = match op {
        op if let Ok(v) = op.parse::<u64>() => 10 * curr + v,
        op if let Some(v) = op.strip_prefix('*') => curr * v.parse::<u64>().unwrap(),
        op if let Some(v) = op.strip_prefix('/') => curr / v.parse::<u64>().unwrap(),
        op if let Some((a, b)) = op.split_once("->") => {
            let mut s = curr.to_string().into_bytes();
            for v in s.iter_mut() {
                if *v == a.as_bytes()[0] {
                    *v = b.as_bytes()[0]
                }
            }
            String::from_utf8(s).unwrap().parse().unwrap()
        }
        "oct" => {
            let mut ds = vec![];
            let mut x = curr;
            while x > 0 {
                ds.push(x % 8);
                x /= 8;
            }
            ds.iter().rev().fold(0, |acc, v| acc * 10 + v)
        }
        "bksp" => curr / 10,
        _ => unreachable!(),
    };
    val
}

fn parse(s: &str) -> impl Iterator<Item = &str> {
    s.trim()
        .split_ascii_whitespace()
        .map(|s| s.trim_matches(&['[', ']']))
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    const I: &str = "[9] [bksp] [*9] [/2] [*5] [oct] [1->9] [0->2] [3]";

    #[test]
    fn it_works() {
        assert_eq!(solve(T), [4268, 35332647]);
        assert_eq!(solve(I), [18787, 41068008]);
    }
}
