pub fn p1(s: &str) -> i64 {
    let mut curr = 0;
    let mut res = 0;
    for b in s.trim().bytes() {
        let next = val(b);
        if curr == next {
            res += 6
        } else {
            res += (next - curr).rem_euclid(6);
        }
        curr = next;
    }
    res
}

// 6 * s.len() - 5
pub fn p2(s: &str) -> i64 {
    let mut freq = [0; 6];
    freq[0] = 1; // start with 'r'
    for b in s.trim().bytes() {
        freq[val(b) as usize] += 1;
    }
    dfs(&mut freq, 0)
}

fn dfs(freq: &mut [i64; 6], curr: usize) -> i64 {
    let mut max_dist = 0;
    let mut targets = vec![];
    let temp = freq[curr];
    freq[curr] = 0;
    for (next, &f) in freq.iter().enumerate() {
        if f == 0 {
            continue;
        }
        let dist = (next as i64 - curr as i64).rem_euclid(6);
        if dist > max_dist {
            max_dist = dist;
            targets = vec![next];
        } else if dist == max_dist {
            targets.push(next);
        }
    }
    let mut res = 0;
    for next in targets {
        res = res.max(max_dist + dfs(freq, next));
    }
    res += 6 * (temp - 1);
    freq[curr] = temp;
    res
}

const fn val(b: u8) -> i64 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1("obbvb"), 16);
        assert_eq!(p1(I), 3883);

        assert_eq!(p2("rybryb"), 32);
        assert_eq!(p2(I), 6367);
    }
}
