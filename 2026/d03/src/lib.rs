use fxhash::FxHashSet;
use utils::parse_with_lens;

pub fn p1(s: &str) -> i32 {
    let ([n, _], it) = parse_with_lens(s, &|x| x);
    let mut set = FxHashSet::default();
    for ([r, c], b) in it {
        if b == b'#' {
            set.insert([r, c]);
        }
    }
    let mut res = 0;
    for &[r, c] in set.iter() {
        for down in 1 + r..n {
            let d = down - r;
            if set.contains(&[r + d, c])
                && set.contains(&[r, c + d])
                && set.contains(&[r + d, c + d])
            {
                res += 1
            }
        }
    }
    res
}

pub fn p2(s: &str) -> i32 {
    let (_, it) = parse_with_lens(s, &|x| x);
    let mut set = FxHashSet::default();
    for ([r, c], b) in it {
        if b == b'#' {
            set.insert([r as i32, c as i32]);
        }
    }
    let mut res = 0;
    for &[r, c] in set.iter() {
        for &[right_r, right_c] in set.iter() {
            if right_r >= r && right_c > c {
                let dr = right_r - r;
                let dc = right_c - c;
                let a = [right_r + dc, right_c - dr];
                let b = [r + dc, c - dr];
                if set.contains(&a) && set.contains(&b) {
                    res += 1;
                }
            }
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"#.###
    .##.#
    ##.##
    .#.#.
    .##.#"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1(T), 1);
        assert_eq!(p1(I), 273);

        assert_eq!(p2(T), 5);
        assert_eq!(p2(I), 972);
    }
}
