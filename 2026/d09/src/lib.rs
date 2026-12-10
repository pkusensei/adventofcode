use utils::parse_with_lens;

//  \ 0 /
//  3 @ 1
//  / 2 \

const BYTES: &[u8; 8] = b"|-F7LJ#.";
const CODES: [u8; 8] = [0b0101, 0b1010, 0b0110, 0b1100, 0b0011, 0b1001, 0, 0b10_000];
const COSTS: [u64; 8] = [2, 3, 5, 7, 11, 13, 0, 0];

fn find_id(b: u8) -> usize {
    BYTES.iter().position(|&v| v == b).unwrap()
}

pub fn p1(s: &str) -> u64 {
    let ([n, _], it) = parse_with_lens(s.trim(), &find_id);
    let mut grid = vec![vec![0; n]; n];
    for ([r, c], v) in it {
        grid[r][c] = v;
    }
    let mut done = false;
    while !done {
        done = true;
        for r in 0..n {
            for c in 0..n {
                if grid[r][c] == 7 {
                    let up = look_up(&grid, r, c);
                    let down = look_down(&grid, r, c);
                    let left = look_left(&grid, r, c);
                    let right = look_right(&grid, r, c);
                    let v = resolve(up, down, left, right);
                    if v != 7 {
                        done = false;
                        grid[r][c] = v;
                    }
                }
            }
        }
    }
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(move |(c, &v)| COSTS[v] * (1 + r as u64 + 1000 * c as u64))
        })
        .sum()
}

fn look_up(grid: &[Vec<usize>], r: usize, c: usize) -> Option<bool> {
    if r == 0 {
        Some(false)
    } else if grid[r - 1][c] < 7 {
        Some(CODES[grid[r - 1][c]] & 0b0100 > 0)
    } else {
        None
    }
}

fn look_down(grid: &[Vec<usize>], r: usize, c: usize) -> Option<bool> {
    if let Some(row) = grid.get(1 + r) {
        if row[c] < 7 {
            Some(CODES[row[c]] & 0b0001 > 0)
        } else {
            None
        }
    } else {
        Some(false)
    }
}

fn look_left(grid: &[Vec<usize>], r: usize, c: usize) -> Option<bool> {
    if c == 0 {
        Some(false)
    } else if grid[r][c - 1] < 7 {
        Some(CODES[grid[r][c - 1]] & 0b0010 > 0)
    } else {
        None
    }
}

fn look_right(grid: &[Vec<usize>], r: usize, c: usize) -> Option<bool> {
    if let Some(&v) = grid[r].get(1 + c) {
        if v < 7 {
            Some(CODES[v] & 0b1000 > 0)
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

fn resolve(up: Option<bool>, down: Option<bool>, left: Option<bool>, right: Option<bool>) -> usize {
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
    find_id(b)
}

pub fn p2(s: &str) -> u64 {
    let ([n, _], it) = parse_with_lens(s.trim(), &find_id);
    let mut grid = vec![vec![0; n]; n];
    let mut dsu = DSU::new(n);
    for ([r, c], v) in it {
        grid[r][c] = v;
        union(n, &mut dsu, r, c, v);
    }
    let mut done = false;
    while !done {
        done = true;
        for r in 0..n {
            for c in 0..n {
                if grid[r][c] == 7 {
                    let b = resolve2(&grid, &mut dsu, r, c);
                    if b != b'.' {
                        let v = find_id(b);
                        done = false;
                        grid[r][c] = v;
                        union(n, &mut dsu, r, c, v);
                    }
                }
            }
        }
    }
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(move |(c, &v)| COSTS[v] * (1 + r as u64 + 1000 * c as u64))
        })
        .sum()
}

fn resolve2(grid: &[Vec<usize>], dsu: &mut DSU, r: usize, c: usize) -> u8 {
    let n = grid.len();

    let mut up_block = r == 0 || b"-LJ#".contains(&BYTES[grid[r - 1][c]]);
    let mut down_block = 1 + r == n || b"-7F#".contains(&BYTES[grid[1 + r][c]]);
    let mut left_block = c == 0 || b"|7J#".contains(&BYTES[grid[r][c - 1]]);
    let mut right_block = 1 + c == n || b"|LF#".contains(&BYTES[grid[r][1 + c]]);

    let up_con = r > 0 && CODES[grid[r - 1][c]] & 0b0100 > 0;
    let down_con = 1 + r < n && CODES[grid[1 + r][c]] & 0b0001 > 0;
    let left_con = c > 0 && CODES[grid[r][c - 1]] & 0b0010 > 0;
    let right_con = 1 + c < n && CODES[grid[r][1 + c]] & 0b1000 > 0;

    let up_maybe = r > 0 && b".|7F".contains(&BYTES[grid[r - 1][c]]);
    let down_maybe = 1 + r < n && b".|LJ".contains(&BYTES[grid[1 + r][c]]);
    let left_maybe = c > 0 && b".-LF".contains(&BYTES[grid[r][c - 1]]);
    let right_maybe = 1 + c < n && b".-7J".contains(&BYTES[grid[r][1 + c]]);

    if !up_block && !up_con && r > 0 && dsu.find([r, c]) == dsu.find([r - 1, c]) {
        up_block = true;
    }
    if !down_block && !down_con && 1 + r < n && dsu.find([r, c]) == dsu.find([1 + r, c]) {
        down_block = true;
    }
    if !left_block && !left_con && c > 0 && dsu.find([r, c]) == dsu.find([r, c - 1]) {
        left_block = true;
    }
    if !right_block && !right_con && 1 + c < n && dsu.find([r, c]) == dsu.find([r, 1 + c]) {
        right_block = true;
    }
    let mut b = b'.';
    if left_block && right_block {
        b = b'|';
    }
    if up_block && down_block {
        b = b'-';
    }
    if left_block && up_block && down_maybe && right_maybe {
        b = b'F'
    }
    if right_block && up_block && down_maybe && left_maybe {
        b = b'7'
    }
    if left_block && down_block && right_maybe && up_maybe {
        b = b'L'
    }
    if right_block && down_block && left_maybe && up_maybe {
        b = b'J'
    }
    if left_block && right_block && (up_con && down_maybe || up_maybe && down_con) {
        b = b'|'
    }
    if up_block && down_block && (left_con && right_maybe || left_maybe && right_con) {
        b = b'-'
    }
    if right_con && down_con {
        b = b'F'
    }
    if right_con && up_con {
        b = b'L'
    }
    if left_con && down_con {
        b = b'7'
    }
    if left_con && up_con {
        b = b'J'
    }
    if up_con && down_con {
        b = b'|'
    }
    if left_con && right_con {
        b = b'-'
    }
    b
}

fn union(n: usize, dsu: &mut DSU, r: usize, c: usize, i: usize) {
    if CODES[i] & 0b0001 > 0 && r > 0 {
        dsu.union([r, c], [r - 1, c]);
    }
    if CODES[i] & 0b0100 > 0 && 1 + r < n {
        dsu.union([r, c], [1 + r, c]);
    }
    if CODES[i] & 0b1000 > 0 && c > 0 {
        dsu.union([r, c], [r, c - 1]);
    }
    if CODES[i] & 0b0010 > 0 && 1 + c < n {
        dsu.union([r, c], [r, 1 + c]);
    }
}

#[derive(Clone)]
struct DSU {
    parent: Vec<usize>,
    rank: Vec<i32>,
    n: usize,
}

impl DSU {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n * n).collect(),
            rank: vec![0; n * n],
            n,
        }
    }

    fn find(&mut self, [r, c]: [usize; 2]) -> usize {
        let v = Self::id_of(self.n, r, c);
        if self.parent[v] != v {
            let pr = self.parent[v] / self.n;
            let pc = self.parent[v] % self.n;
            self.parent[v] = self.find([pr, pc]);
        }
        self.parent[v]
    }

    fn union(&mut self, x: [usize; 2], y: [usize; 2]) {
        let [rx, ry] = [x, y].map(|v| self.find(v));
        if rx == ry {
            return;
        }
        match self.rank[rx].cmp(&self.rank[ry]) {
            std::cmp::Ordering::Less => self.parent[rx] = ry,
            std::cmp::Ordering::Equal => {
                self.parent[ry] = rx;
                self.rank[rx] += 1;
            }
            std::cmp::Ordering::Greater => self.parent[ry] = rx,
        }
    }

    const fn id_of(n: usize, r: usize, c: usize) -> usize {
        r * n + c
    }
}

pub fn solve(s: &str) -> u64 {
    let ([n, _], it) = parse_with_lens(s.trim(), &find_id);
    let mut grid = vec![vec![0; n]; n];
    let mut count = 0;
    for ([r, c], v) in it {
        grid[r][c] = v;
        count += usize::from(v != 6);
    }
    // let mut done = false;
    // while !done {
    //     done = true;
    //     for r in 0..n {
    //         for c in 0..n {
    //             if grid[r][c] == 7 {
    //                 let up = look_up(&grid, r, c);
    //                 let down = look_down(&grid, r, c);
    //                 let left = look_left(&grid, r, c);
    //                 let right = look_right(&grid, r, c);
    //                 let v = resolve(up, down, left, right);
    //                 if v != 7 {
    //                     done = false;
    //                     grid[r][c] = v;
    //                 }
    //             }
    //         }
    //     }
    // }
    let mut seen = vec![vec![false; n]; n];
    dfs(&mut grid, 0, 0, count, &mut seen);
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(move |(c, &v)| COSTS[v] * (1 + r as u64 + 1000 * c as u64))
        })
        .sum()
}

//  \ 0 /
//  3 @ 1
//  / 2 \

fn dfs(grid: &mut [Vec<usize>], r: usize, c: usize, count: usize, seen: &mut [Vec<bool>]) -> bool {
    let n = grid.len();
    seen[r][c] = true;
    match grid[r][c] {
        0 => {
            if go_down(grid, r, c, count, seen, n) || go_up(grid, r, c, count, seen) {
                return true;
            }
        }
        1 => {
            if go_right(grid, r, c, count, seen, n) || go_left(grid, r, c, count, seen) {
                return true;
            }
        }
        2 => {
            if go_right(grid, r, c, count, seen, n) || go_down(grid, r, c, count, seen, n) {
                return true;
            }
        }
        3 => {
            if go_down(grid, r, c, count, seen, n) || go_left(grid, r, c, count, seen) {
                return true;
            }
        }
        4 => {
            if go_up(grid, r, c, count, seen) || go_right(grid, r, c, count, seen, n) {
                return true;
            }
        }
        5 => {
            if go_left(grid, r, c, count, seen) || go_down(grid, r, c, count, seen, n) {
                return true;
            }
        }
        6 => return false,
        _ => {
            let up = look_up(&grid, r, c);
            let down = look_down(&grid, r, c);
            let left = look_left(&grid, r, c);
            let right = look_right(&grid, r, c);
            if up.is_none_or(|v| v == true)
                && down.is_none_or(|v| v == true)
                && !(left == Some(true) || right == Some(true))
            {
                grid[r][c] = 0;
                if go_up(grid, r, c, count, seen) || go_down(grid, r, c, count, seen, n) {
                    return true;
                }
            }
            if left.is_none_or(|v| v == true)
                && right.is_none_or(|v| v == true)
                && !(up == Some(true) || down == Some(true))
            {
                grid[r][c] = 1;
                if go_left(grid, r, c, count, seen) || go_right(grid, r, c, count, seen, n) {
                    return true;
                }
            }
            if right.is_none_or(|v| v == true)
                && down.is_none_or(|v| v == true)
                && !(up == Some(true) || left == Some(true))
            {
                grid[r][c] = 2;
                if go_right(grid, r, c, count, seen, n) || go_down(grid, r, c, count, seen, n) {
                    return true;
                }
            }
            if left.is_none_or(|v| v == true)
                && down.is_none_or(|v| v == true)
                && !(up == Some(true) || right == Some(true))
            {
                grid[r][c] = 3;
                if go_left(grid, r, c, count, seen) || go_down(grid, r, c, count, seen, n) {
                    return true;
                }
            }
            if up.is_none_or(|v| v == true)
                && right.is_none_or(|v| v == true)
                && !(down == Some(true) || left == Some(true))
            {
                grid[r][c] = 4;
                if go_up(grid, r, c, count, seen) || go_right(grid, r, c, count, seen, n) {
                    return true;
                }
            }
            if up.is_none_or(|v| v == true)
                && left.is_none_or(|v| v == true)
                && !(right == Some(true) || down == Some(true))
            {
                grid[r][c] = 5;
                if go_up(grid, r, c, count, seen) || go_left(grid, r, c, count, seen) {
                    return true;
                }
            }
            grid[r][c] = 7;
        }
    }
    seen[r][c] = false;
    false
}

fn go_left(
    grid: &mut [Vec<usize>],
    r: usize,
    c: usize,
    count: usize,
    seen: &mut [Vec<bool>],
) -> bool {
    if 0 < c {
        if r == 0 && c == 1 {
            return count == 1;
        }
        if !seen[r][c - 1] {
            seen[r][c - 1] = true;
            if dfs(grid, r, c - 1, count - 1, seen) {
                return true;
            } else {
                seen[r][c - 1] = false;
            }
        }
    }
    false
}

fn go_right(
    grid: &mut [Vec<usize>],
    r: usize,
    c: usize,
    count: usize,
    seen: &mut [Vec<bool>],
    n: usize,
) -> bool {
    if 1 + c < n && !seen[r][1 + c] {
        seen[r][1 + c] = true;
        if dfs(grid, r, 1 + c, count - 1, seen) {
            return true;
        } else {
            seen[r][1 + c] = false;
        }
    }
    false
}

fn go_up(
    grid: &mut [Vec<usize>],
    r: usize,
    c: usize,
    count: usize,
    seen: &mut [Vec<bool>],
) -> bool {
    if 0 < r {
        if r == 1 && c == 0 {
            return count == 1;
        }
        if !seen[r - 1][c] {
            seen[r - 1][c] = true;
            if dfs(grid, r - 1, c, count - 1, seen) {
                return true;
            } else {
                seen[r - 1][c] = false;
            }
        }
    }
    false
}

fn go_down(
    grid: &mut [Vec<usize>],
    r: usize,
    c: usize,
    count: usize,
    seen: &mut [Vec<bool>],
    n: usize,
) -> bool {
    if 1 + r < n && !seen[1 + r][c] {
        seen[1 + r][c] = true;
        if dfs(grid, 1 + r, c, count - 1, seen) {
            return true;
        } else {
            seen[1 + r][c] = false;
        }
    }
    false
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

    const T2: &str = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#;

    #[test]
    fn it_works() {
        assert_eq!(p1(T), 290521);
        assert_eq!(p1(I), 7900614718);

        assert_eq!(p2(T), 662985);
        assert_eq!(p2(T2), 2663193);
        assert_eq!(p2(I), 8724107804);

        assert_eq!(solve(T), 662985);
        assert_eq!(solve(T2), 2663193);
        // assert_eq!(solve(I), 8724107804);
    }
}
