use utils::parse_with_lens;

//  \ 0 /
//  3 @ 1
//  / 2 \

const BYTES: &[u8; 8] = b"|-F7LJ#.";
const CODES: [u8; 8] = [0b0101, 0b1010, 0b0110, 0b1100, 0b0011, 0b1001, 0, 0b10_000];
const COSTS: [u64; 8] = [2, 3, 5, 7, 11, 13, 0, 0];

pub fn p1(s: &str) -> u64 {
    let ([n, _], it) = parse_with_lens(s.trim(), &|b| BYTES.iter().position(|&v| v == b).unwrap());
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

pub fn p2(s: &str) -> u64 {
    let ([n, _], it) = parse_with_lens(s.trim(), &|b| BYTES.iter().position(|&v| v == b).unwrap());
    let mut grid = vec![vec![0; n]; n];
    let mut dsu = DSU::new(n * n);
    for ([r, c], v) in it {
        grid[r][c] = v;
        connect(n, &mut dsu, r, c, v);
    }
    let mut done = false;
    while !done {
        done = true;
        for r in 0..n {
            for c in 0..n {
                if grid[r][c] == 7 {
                    let mut up = look_up(&grid, r, c);
                    let mut down = look_down(&grid, r, c);
                    let mut left = look_left(&grid, r, c);
                    let mut right = look_right(&grid, r, c);
                    if up != Some(true)
                        && r > 0
                        && dsu.find(DSU::id_of(n, r, c)) == dsu.find(DSU::id_of(n, r - 1, c))
                    {
                        up = Some(false);
                    }
                    if down != Some(true)
                        && 1 + r < n
                        && dsu.find(DSU::id_of(n, r, c)) == dsu.find(DSU::id_of(n, 1 + r, c))
                    {
                        down = Some(false);
                    }
                    if left.is_none()
                        && c > 0
                        && dsu.find(DSU::id_of(n, r, c)) == dsu.find(DSU::id_of(n, r, c - 1))
                    {
                        left = Some(false);
                    }
                    if right.is_none()
                        && 1 + c < n
                        && dsu.find(DSU::id_of(n, r, c)) == dsu.find(DSU::id_of(n, r, 1 + c))
                    {
                        right = Some(false);
                    }
                    let v = resolve(up, down, left, right);
                    if v != 7 {
                        done = false;
                        grid[r][c] = v;
                        connect(n, &mut dsu, r, c, v);
                    }
                }
            }
        }
    }
    for r in grid.iter() {
        let v: Vec<_> = r.iter().map(|&i| BYTES[i]).collect();
        println!("{}", String::from_utf8(v).unwrap());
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

fn connect(n: usize, dsu: &mut DSU, r: usize, c: usize, i: usize) {
    if CODES[i] & 0b0001 > 0 && r > 0 {
        dsu.union(DSU::id_of(n, r, c), DSU::id_of(n, r - 1, c));
    }
    if CODES[i] & 0b0100 > 0 && 1 + r < n {
        dsu.union(DSU::id_of(n, r, c), DSU::id_of(n, 1 + r, c));
    }
    if CODES[i] & 0b1000 > 0 && c > 0 {
        dsu.union(DSU::id_of(n, r, c), DSU::id_of(n, r, c - 1));
    }
    if CODES[i] & 0b0010 > 0 && 1 + c < n {
        dsu.union(DSU::id_of(n, r, c), DSU::id_of(n, r, 1 + c));
    }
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
    BYTES.iter().position(|&v| v == b).unwrap()
}

struct DSU {
    parent: Vec<usize>,
    rank: Vec<i32>,
}

impl DSU {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    fn find(&mut self, v: usize) -> usize {
        if self.parent[v] != v {
            self.parent[v] = self.find(self.parent[v]);
        }
        self.parent[v]
    }

    fn union(&mut self, x: usize, y: usize) {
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

        assert_eq!(p2(T), 662985);
        assert_eq!(p2(I), 662985);
    }
}
