use fxhash::FxHashMap;
use itertools::Itertools;
use z3::{Solver, ast::Int};

pub fn p1(s: &str) -> [i32; 2] {
    let rules: FxHashMap<_, _> = parse(s).collect();
    dfs("SHOVEL", &rules, &mut FxHashMap::default())
}

pub fn p2(s: &str) -> [i64; 2] {
    let [x, y] = [0, 1].map(|i| z3_solve(s, i));
    [x, y]
}

fn z3_solve(s: &str, idx: usize) -> i64 {
    let solver = Solver::new();
    let mut asts = vec![];
    let mut ids = FxHashMap::default();
    for (node, r) in parse(s) {
        match r {
            Rule::At(c) => {
                let i = find(&mut asts, &mut ids, node);
                solver.assert(asts[i].eq(c[idx]));
            }
            Rule::From(d, other) => {
                let node = find(&mut asts, &mut ids, node);
                let other = find(&mut asts, &mut ids, other);
                solver.assert(asts[node].eq(&asts[other] + d[idx]));
            }
            Rule::Between([a, b]) => {
                let [a, b, c] = [a, b, node].map(|v| find(&mut asts, &mut ids, v));
                solver.assert((&asts[a] + &asts[b]).eq(2 * &asts[c]));
            }
        }
    }
    let x = find(&mut asts, &mut ids, "X");
    let x = solver.check_and_get_model(&asts[x], true).unwrap();
    x.as_i64().unwrap()
}

fn find<'a>(asts: &mut Vec<Int>, ids: &mut FxHashMap<&'a str, usize>, node: &'a str) -> usize {
    if let Some(v) = ids.get(node) {
        *v
    } else {
        ids.insert(node, asts.len());
        asts.push(Int::fresh_const(node));
        asts.len() - 1
    }
}

fn dfs<'a>(
    node: &'a str,
    rules: &FxHashMap<&'a str, Rule<'a>>,
    memo: &mut FxHashMap<&'a str, Coord>,
) -> Coord {
    if let Some(&v) = memo.get(node) {
        return v;
    }
    let res = match rules[node] {
        Rule::At(c) => c,
        Rule::From([dx, dy], p) => {
            let [x, y] = dfs(p, rules, memo);
            [dx + x, y + dy]
        }
        Rule::Between([a, b]) => {
            let [a, b] = [a, b].map(|v| dfs(v, rules, memo));
            [0, 1].map(|i| (a[i] + b[i]) / 2)
        }
    };
    memo.insert(node, res);
    res
}

fn parse(s: &str) -> impl Iterator<Item = (&str, Rule<'_>)> {
    fn f(s: &str) -> [i32; 2] {
        let (a, b) = s.split_once(',').unwrap();
        [a.parse().unwrap(), b.parse().unwrap()]
    }

    s.lines().map(|line| {
        let segs = line.trim().split_ascii_whitespace().collect_vec();
        let r = match segs.as_slice() {
            [_, _, "at", c] => Rule::At(f(c)),
            [_, _, d, "from", a] => Rule::From(f(*d), a),
            [_, _, "between", a, _, b] => Rule::Between([a, b]),
            _ => unreachable!(),
        };
        (segs[0], r)
    })
}

type Coord = [i32; 2];

#[derive(Debug, Clone, Copy)]
enum Rule<'a> {
    At([i32; 2]),
    From([i32; 2], &'a str),
    Between([&'a str; 2]),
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

        assert_eq!(p2(I), [10783, 16349]);
    }
}
