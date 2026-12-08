use itertools::Itertools;

pub fn p1(s: &str) -> String {
    let (s, [start, len]) = parse(s);
    let mut s = s.as_bytes().to_vec();
    for i in 0.. {
        let temp = s[i..].iter().take(1 + i).copied().rev().collect_vec();
        s.extend(temp);
        if s.len() > start + len {
            break;
        }
    }
    str::from_utf8(&s[start - 1..start - 1 + len])
        .unwrap()
        .to_owned()
}

// x(1+x)/2 = start
// x^2 + x - 2*start=0
// (sqrt(1+8*start) - 1) / 2
pub fn p2(s: &str) -> String {
    let (s, [start, len]) = parse(s);
    let start = start + 100_000_000_000_000;
    let res = (0..len)
        .map(|i| find(s.as_bytes(), start - 1 + i))
        .collect();
    String::from_utf8(res).unwrap()
}

// Credits to u/Outrageous72
fn find(s: &[u8], mut idx: usize) -> u8 {
    let n = s.len();
    while idx >= n {
        let offset = idx - n;
        let target = 1 + offset;
        let len = {
            let x = ((1 + 8 * target).isqrt() - 1) / 2;
            if choose_2(x) == target { x } else { 1 + x }
        };
        let block_end = choose_2(len);
        let block_start = block_end - len;
        let block_offset = offset - block_start;
        idx = 2 * len - 2 - block_offset;
    }
    s[idx]
}

const fn choose_2(x: usize) -> usize {
    x * (1 + x) / 2
}

fn parse(s: &str) -> (&str, [usize; 2]) {
    let segs = s.lines().collect_vec();
    let vs = [1, 2].map(|i| {
        segs[i]
            .trim()
            .split_ascii_whitespace()
            .last()
            .and_then(|s| s.parse().ok())
            .unwrap()
    });
    (segs[0].trim().split_ascii_whitespace().last().unwrap(), vs)
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"Seed: abcde
    Password start: 60
    Password length: 8"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1(T), "dceacbed");
        assert_eq!(p1(I), "kmtfcdmtqtqwcdmk");

        assert_eq!(p2(T), "edebcaac");
        assert_eq!(p2(I), "cftmkfqwmdcmkfqw")
    }
}
