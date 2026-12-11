use itertools::Itertools;

pub fn p1(s: &str) -> i64 {
    let mut acc = 2026;
    for line in s.trim().lines() {
        let segs: Vec<_> = line.trim().split_ascii_whitespace().collect();
        match &segs[2..] {
            ["acc", "+", x] => acc += x.parse::<i64>().unwrap(),
            ["acc", "+", x, "if", _, c, y] => {
                let [x, y] = [x, y].map(|s| s.parse::<i64>().unwrap());
                if (comp(c))(acc, y) {
                    acc += x
                }
            }
            [x, "-", "acc"] => acc = x.parse::<i64>().unwrap() - acc,
            [x, "-", "acc", "if", _, c, y] => {
                let [x, y] = [x, y].map(|s| s.parse::<i64>().unwrap());
                if (comp(c))(acc, y) {
                    acc = x - acc
                }
            }
            _ => (),
        }
    }
    acc
}

fn comp(s: &str) -> fn(i64, i64) -> bool {
    if s == ">" { |a, b| a > b } else { |a, b| a < b }
}

pub fn p2(s: &str) -> i64 {
    let mut acc = vec![[2026, 2026]];
    for line in s.trim().lines().rev() {
        let segs: Vec<_> = line.trim().split_ascii_whitespace().collect();
        match &segs[2..] {
            ["acc", "+", x] => {
                acc = acc
                    .iter()
                    .map(|&v| negate(v, x.parse().unwrap(), true))
                    .collect();
            }
            ["acc", "+", x, "if", _, comp, y] => {
                acc = back_prop(&acc, x, comp, y, true);
            }
            [x, "-", "acc"] => {
                acc = acc
                    .iter()
                    .map(|&v| negate(v, x.parse().unwrap(), false))
                    .collect();
            }
            [x, "-", "acc", "if", _, comp, y] => {
                acc = back_prop(&acc, x, comp, y, false);
            }
            _ => (),
        }
    }
    acc.iter().map(|[a, b]| b - a + 1).sum()
}

fn back_prop(acc: &[[i64; 2]], x: &str, comp: &str, y: &str, plus: bool) -> Vec<[i64; 2]> {
    let [x, y] = [x, y].map(|s| s.parse::<i64>().unwrap());
    let [no_fit, fit] = find_range(comp, y);
    let curr = acc.iter().map(|&v| negate(v, x, plus)).collect_vec();
    let mut res = acc.iter().map(|&a| intersect(a, no_fit)).collect_vec();
    res.extend(curr.iter().map(|&a| intersect(a, fit)));
    merge(&res)
}

fn merge(acc: &[[i64; 2]]) -> Vec<[i64; 2]> {
    let acc = acc
        .into_iter()
        .filter(|&[a, b]| a <= b)
        .copied()
        .sorted_unstable()
        .collect_vec();
    let mut res = vec![];
    let mut start = acc[0][0];
    let mut end = acc[0][1];
    for [a, b] in acc {
        if 1 + end < a {
            res.push([start, end]);
            start = a;
            end = b
        } else {
            end = end.max(b);
        }
    }
    res.push([start, end]);
    res
}

fn find_range(comp: &str, y: i64) -> [[i64; 2]; 2] {
    let no_fit = if comp == ">" {
        [i64::MIN, y]
    } else {
        [y, i64::MAX]
    };
    let fit = if comp == ">" {
        [1 + y, i64::MAX]
    } else {
        [i64::MIN, y - 1]
    };
    [no_fit, fit]
}

const fn negate([a, b]: [i64; 2], x: i64, plus: bool) -> [i64; 2] {
    if plus { [a - x, b - x] } else { [x - b, x - a] }
}

fn intersect(a: [i64; 2], b: [i64; 2]) -> [i64; 2] {
    [a[0].max(b[0]), a[1].min(b[1])]
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"acc = acc + 48 if acc < 460
    acc = 1538 - acc
    acc = 2109 - acc if acc > 1055
    acc = acc + 513
    acc = acc + -8 if acc > 1554
    acc = 3937 - acc
    acc = 4773 - acc if acc > 2385
    acc = acc + 1 if acc > 2380
    acc = 4765 - acc if acc < 2382
    acc = acc + -1 if acc < 2384
    acc = 4769 - acc if acc < 2385
    acc = acc + -359"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1(T), 3545);
        assert_eq!(p1(I), 8664832);

        assert_eq!(p2(T), 40);
        assert_eq!(p2(I), 131253307259968);
    }
}
