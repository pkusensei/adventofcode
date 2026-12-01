use itertools::Itertools;

pub fn solve(s: &str) -> [u64; 2] {
    let arr = s
        .lines()
        .map(|s| s.trim().parse::<u64>().unwrap())
        .counts()
        .into_iter()
        .sorted_unstable_by_key(|&(_val, f)| f)
        .map(|(v, _f)| v)
        .collect_vec();
    let p1 = arr.iter().rev().take(3).product();
    let p2 = arr.iter().take(3).product();
    [p1, p2]
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(solve(T), [186276, 193050]);
        assert_eq!(solve(I), [609261609, 136550880]);
    }
}
