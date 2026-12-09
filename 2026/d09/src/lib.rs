use utils::parse_with_lens;

//  \ 0 /
//  3 @ 1
//  / 2 \

const fn encode(b: u8) -> u8 {
    match b {
        //        3210
        b'|' => 0b0101,
        b'-' => 0b1010,
        b'F' => 0b0110,
        b'7' => 0b1100,
        b'L' => 0b0011,
        b'J' => 0b1001,
        b'#' => 0,
        _ => 0b10_000,
    }
}

const fn cost(v: u8, r: usize, c: usize) -> u64 {
    let base = match v {
        0b0101 => 2,
        0b1010 => 3,
        0b0110 => 5,
        0b1100 => 7,
        0b0011 => 11,
        0b1001 => 13,
        _ => 0,
    };
    base * (1 + r as u64 + 1000 * c as u64)
}

fn look_up(grid: &[Vec<u8>], r: usize, c: usize) -> Option<bool> {
    if r == 0 {
        Some(false)
    } else if grid[r - 1][c] < 0b10_000 {
        Some(grid[r - 1][c] & 0b0100 > 0)
    } else {
        None
    }
}

fn look_down(grid: &[Vec<u8>], r: usize, c: usize) -> Option<bool> {
    if let Some(row) = grid.get(1 + r) {
        if row[c] < 0b10_000 {
            Some(row[c] & 0b0001 > 0)
        } else {
            None
        }
    } else {
        Some(false)
    }
}

fn look_left(grid: &[Vec<u8>], r: usize, c: usize) -> Option<bool> {
    if c == 0 {
        Some(false)
    } else if grid[r][c - 1] < 0b10_000 {
        Some(grid[r][c - 1] & 0b0010 > 0)
    } else {
        None
    }
}

fn look_right(grid: &[Vec<u8>], r: usize, c: usize) -> Option<bool> {
    if let Some(&v) = grid[r].get(1 + c) {
        if v < 0b10_000 {
            Some(v & 0b1000 > 0)
        } else {
            None
        }
    } else {
        Some(false)
    }
}

fn both(a: Option<bool>, b: Option<bool>, v: bool) -> bool {
    a.zip(b).is_some_and(|(a, b)| a == b && a == v)
}

pub fn p1(s: &str) -> u64 {
    let ([n, _], it) = parse_with_lens(s.trim(), &encode);
    let mut grid = vec![vec![0; n]; n];
    for ([r, c], v) in it {
        grid[r][c] = v;
    }
    let mut done = false;
    while !done {
        done = true;
        for r in 0..n {
            for c in 0..n {
                if grid[r][c] == 0b10_000 {
                    let up = look_up(&grid, r, c);
                    let down = look_down(&grid, r, c);
                    let left = look_left(&grid, r, c);
                    let right = look_right(&grid, r, c);
                    let b = if both(up, down, true) || both(left, right, false) {
                        b'|'
                    } else if both(left, right, true) || both(up, down, false) {
                        b'-'
                    } else if both(down, right, true) || both(up, left, false) {
                        b'F'
                    } else if both(down, left, true) || both(up, right, false) {
                        b'7'
                    } else if both(up, right, true) || both(down, left, false) {
                        b'L'
                    } else if both(up, left, true) || both(down, right, false) {
                        b'J'
                    } else {
                        b'.'
                    };
                    if b != b'.' {
                        done = false;
                        grid[r][c] = encode(b);
                    }
                }
            }
        }
    }
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| row.iter().enumerate().map(move |(c, &v)| cost(v, r, c)))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = r#"...#..
    ......
    F...F.
    L..7..
    ......
    ...#.."#;

    const I: &str = include_str!("../input.txt");

    #[test]
    fn it_works() {
        assert_eq!(p1(T), 290521);
        assert_eq!(p1(I), 7900614718);
    }
}
