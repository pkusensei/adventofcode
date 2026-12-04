pub fn p1(s: &str) -> usize {
    s.lines().map(|s| f(s.trim())).sum()
}

pub fn p2(s: &str) -> usize {
    let s: String = s.lines().map(|s| s.trim()).collect();
    f(&s)
}

fn f(s: &str) -> usize {
    let s = s.as_bytes();
    let n = s.len();
    'out: for len in 1..=n {
        let mut temp = s[..len].to_vec();
        for ch in s.chunks(len).skip(1) {
            for (a, b) in temp.iter_mut().zip(ch) {
                if *a == b'?' {
                    *a = *b; // assume equal
                }
                if *a != *b && *b != b'?' {
                    continue 'out;
                }
            }
        }
        return len;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"rgbrgbrgbr
    ?rv
    o??v???y
    ??bg?v??
    ??b?????
    ???"#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(f("rgbrgbrgbr"), 3);
        assert_eq!(f("?rv"), 2);
        assert_eq!(f("o??v???y"), 5);

        assert_eq!(p1(T), 16);
        assert_eq!(p1(I), 8023);

        assert_eq!(p2(T), 29);
        assert_eq!(p2(I), 1524);
    }
}
