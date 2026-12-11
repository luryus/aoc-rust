use aoclib::coord2::Coord2;
use itertools::Itertools;
use ndarray::Array2;
use std::{
    collections::{HashSet, VecDeque},
    io,
};

#[derive(Debug, Default, Clone, PartialEq)]
struct Trace {
    l: Option<bool>,
    r: Option<bool>,
    u: Option<bool>,
    d: Option<bool>,
}

impl Trace {
    fn complete(&self) -> bool {
        self.l.is_some() && self.r.is_some() && self.u.is_some() && self.d.is_some()
    }
    fn counts(&self) -> (u8, u8) {
        let (mut f, mut t) = (0, 0);
        for d in [&self.l, &self.r, &self.u, &self.d] {
            if let Some(x) = d {
                if *x {
                    t += 1
                } else {
                    f += 1
                };
            }
        }
        (f, t)
    }

    fn fill(&mut self) {
        let (falses, trues) = self.counts();
        if trues == 2 {
            self.l.get_or_insert(false);
            self.r.get_or_insert(false);
            self.u.get_or_insert(false);
            self.d.get_or_insert(false);
        } else if falses == 2 {
            self.l.get_or_insert(true);
            self.r.get_or_insert(true);
            self.u.get_or_insert(true);
            self.d.get_or_insert(true);
        }
    }

    fn valid(&self) -> bool {
        !self.complete() || {
            let (falses, trues) = self.counts();
            falses == 2 && trues == 2
        }
    }

    fn byte(&self) -> u8 {
        match (self.l, self.r, self.u, self.d) {
            (Some(false), Some(false), Some(true), Some(true)) => b'|',
            (Some(true), Some(true), Some(false), Some(false)) => b'-',
            (Some(false), Some(true), Some(false), Some(true)) => b'F',
            (Some(true), Some(false), Some(false), Some(true)) => b'7',
            (Some(false), Some(true), Some(true), Some(false)) => b'L',
            (Some(true), Some(false), Some(true), Some(false)) => b'J',
            _ => b'.',
        }
    }

    fn print_time(&self) -> Option<usize> {
        match self.byte() {
            b'|' => Some(2),
            b'-' => Some(3),
            b'F' => Some(5),
            b'7' => Some(7),
            b'L' => Some(11),
            b'J' => Some(13),
            _ => None,
        }
    }

    fn dir(&self, c: Coord2, from: Coord2) -> Coord2<isize> {
        let d = c.signed_sub(from);
        match (d, self.byte()) {
            (Coord2::RIGHT, b'-') => Coord2::RIGHT,
            (Coord2::LEFT, b'-') => Coord2::LEFT,
            (Coord2::UP, b'|') => Coord2::UP,
            (Coord2::DOWN, b'|') => Coord2::DOWN,
            (Coord2::UP, b'F') => Coord2::RIGHT,
            (Coord2::LEFT, b'F') => Coord2::DOWN,
            (Coord2::UP, b'7') => Coord2::LEFT,
            (Coord2::RIGHT, b'7') => Coord2::DOWN,
            (Coord2::DOWN, b'L') => Coord2::RIGHT,
            (Coord2::LEFT, b'L') => Coord2::UP,
            (Coord2::DOWN, b'J') => Coord2::LEFT,
            (Coord2::RIGHT, b'J') => Coord2::UP,
            _ => unreachable!("{d}, {}, {self:?}", self.byte() as char),
        }
    }

    fn edges(&self) -> Vec<Coord2<isize>> {
        let mut res = vec![];
        if self.u == Some(true) {
            res.push(Coord2::UP);
        }
        if self.l == Some(true) {
            res.push(Coord2::LEFT);
        }
        if self.d == Some(true) {
            res.push(Coord2::DOWN);
        }
        if self.r == Some(true) {
            res.push(Coord2::RIGHT);
        }
        res
    }

    fn fork(&self) -> Vec<Self> {
        let (falses, trues) = self.counts();
        if falses + trues != 2 {
            return vec![];
        }
        let mut res = vec![];
        if self.l.is_none() {
            let mut x = self.clone();
            x.l = Some(true);
            x.fill();
            res.push(x);
        }
        if self.r.is_none() {
            let mut x = self.clone();
            x.r = Some(true);
            x.fill();
            res.push(x);
        }
        if self.u.is_none() {
            let mut x = self.clone();
            x.u = Some(true);
            x.fill();
            res.push(x);
        }
        if self.d.is_none() {
            let mut x = self.clone();
            x.d = Some(true);
            x.fill();
            res.push(x);
        }

        res
    }
}

#[derive(Debug, Clone)]
enum Tile {
    Obs,
    Trace(Trace),
}

impl Tile {
    fn print_time(&self) -> Option<usize> {
        match self {
            Tile::Obs => None,
            Tile::Trace(t) => t.print_time(),
        }
    }
    fn byte(&self) -> u8 {
        match self {
            Tile::Obs => b'#',
            Tile::Trace(t) => t.byte(),
        }
    }
    fn trace(&self) -> Option<&Trace> {
        match self {
            Self::Trace(t) => Some(t),
            _ => None,
        }
    }
}

impl TryFrom<u8> for Tile {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'#' => Ok(Tile::Obs),
            b'.' => Ok(Tile::Trace(Default::default())),
            b'|' => Ok(Tile::Trace(Trace {
                    u: Some(true),
                    d: Some(true),
                    ..Default::default()
                })),
            b'-' => Ok(Tile::Trace(Trace {
                    l: Some(true),
                    r: Some(true),
                    ..Default::default()
                })),
            b'F' => Ok(Tile::Trace(Trace {
                    d: Some(true),
                    r: Some(true),
                    ..Default::default()
                })),
            b'7' => Ok(Tile::Trace(Trace {
                    d: Some(true),
                    l: Some(true),
                    ..Default::default()
                })),
            b'L' => Ok(Tile::Trace(Trace {
                    u: Some(true),
                    r: Some(true),
                    ..Default::default()
                })),
            b'J' => Ok(Tile::Trace(Trace {
                    u: Some(true),
                    l: Some(true),
                    ..Default::default()
                })),
            x => Err(x),
        }
    }
}

fn part1(input: &Array2<Tile>) -> (Array2<Tile>, usize) {
    let mut g = input.clone();
    let mut dirty = true;
    let (h, w) = g.dim();
    while dirty {
        dirty = false;

        for c in (0..h).cartesian_product(0..w).map(|c| Coord2::from(c)) {
            dirty |= update(c, &mut g).unwrap();
        }
    }

    let sum = g
        .indexed_iter()
        .flat_map(|(c, v)| v.print_time().map(|t| t * (1 + c.0 + c.1 * 1000)))
        .sum();
    (g, sum)
}

fn check_neighbour(c: Coord2, dir: Coord2<isize>, g: &Array2<Tile>) -> Option<bool> {
    let Some(nc) = c.checked_add_with_upper(dir, g.dim()) else {
        return Some(false);
    };
    let n = match &g[nc] {
        Tile::Obs => return Some(false),
        Tile::Trace(trace) => trace,
    };
    let nf = match dir {
        Coord2::LEFT => &n.r,
        Coord2::RIGHT => &n.l,
        Coord2::UP => &n.d,
        Coord2::DOWN => &n.u,
        _ => unreachable!(),
    };
    *nf
}

fn update(c: Coord2, g: &mut Array2<Tile>) -> Option<bool> {
    let mut dirty = false;
    let new;
    match &g[c] {
        Tile::Trace(trace) if !trace.complete() => {
            let mut t = trace.clone();
            if trace.l.is_none()
                && let Some(l) = check_neighbour(c, Coord2::LEFT, &g)
            {
                t.l = Some(l);
                dirty = true;
            }
            if trace.r.is_none()
                && let Some(r) = check_neighbour(c, Coord2::RIGHT, &g)
            {
                t.r = Some(r);
                dirty = true;
            }
            if trace.u.is_none()
                && let Some(u) = check_neighbour(c, Coord2::UP, &g)
            {
                t.u = Some(u);
                dirty = true;
            }
            if trace.d.is_none()
                && let Some(d) = check_neighbour(c, Coord2::DOWN, &g)
            {
                t.d = Some(d);
                dirty = true;
            }
            t.fill();
            if !t.valid() {
                return None;
            }
            new = Tile::Trace(t);
        }
        _ => return Some(false),
    }
    g[c] = new;
    Some(dirty)
}

fn update_walk(start: Coord2, g: &mut Array2<Tile>) -> Option<HashSet<Coord2>> {
    let mut q = VecDeque::new();
    q.push_back(start);
    let mut changed = HashSet::new();
    let mut first = true;

    while let Some(c) = q.pop_front() {
        let updated = update(c, g);
        if updated == Some(true) {
            first = false;
            changed.insert(c);
            q.extend(
                [Coord2::LEFT, Coord2::RIGHT, Coord2::UP, Coord2::DOWN]
                    .into_iter()
                    .filter_map(|d| c.checked_add_with_upper(d, g.dim())),
            );
        } else if updated == None {
            return None;
        } else if first {
            q.extend(
                [Coord2::LEFT, Coord2::RIGHT, Coord2::UP, Coord2::DOWN]
                    .into_iter()
                    .filter_map(|d| c.checked_add_with_upper(d, g.dim())),
            );
        }
    }
    Some(changed)
}

fn part2(mut input: Array2<Tile>) -> usize {
    let mut dirty = true;
    while dirty {
        dirty = false;
        for c in (0..(input.dim().0)).cartesian_product(0..input.dim().1) {
            let c: Coord2 = c.into();
            let v = &input[c];
            if v.byte() != b'.' {
                continue;
            }
            let t = v.trace().unwrap();
            let fs = t.fork();
            if fs.len() != 2 {
                continue;
            };

            let mut bad = vec![];

            for f in &fs {
                let mut g = input.clone();
                g[c] = Tile::Trace(f.clone());
                let Some(changed) = update_walk(c.into(), &mut g) else {
                    bad.push(f.clone());
                    break;
                };
                for ch in changed {
                    if find_loop(ch, &g) {
                        bad.push(f.clone());
                        break;
                    }
                }
            }
            assert!(bad.len() <= 1);
            if let Some(b) = bad.pop() {
                let good = fs.into_iter().find(|x| x != &b).clone().unwrap();
                dirty = true;
                input[c] = Tile::Trace(good);
                update_walk(c.into(), &mut input);
            }
        }
    }

    assert!(!input.iter().any(|t| t.byte() == b'.'));
    let sum = input
        .indexed_iter()
        .flat_map(|(c, v)| v.print_time().map(|t| t * (1 + c.0 + c.1 * 1000)))
        .sum();
    sum
}

fn find_loop(ch: Coord2, g: &Array2<Tile>) -> bool {
    let t = g[ch].trace().unwrap();
    if !t.complete() {
        return false;
    }
    let d = t.edges()[0];
    let from = ch.strict_add_signed(d);

    let mut visited = vec![from];
    return step(ch, from, g, &mut visited);

    fn step(c: Coord2, from: Coord2, g: &Array2<Tile>, visited: &mut Vec<Coord2>) -> bool {
        if visited.contains(&c) {
            return true;
        }
        if visited.len() > 4000 {
            return false;
        }
        let t = g[c].trace().unwrap();
        if !t.complete() {
            return false;
        }
        let d = t.dir(c, from);
        let n = c.strict_add_signed(d);
        visited.push(c);
        step(n, c, g, visited)
    }
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_byte_matrix()?;
    let input = input.map(|&x| x.try_into().unwrap());

    let (g, p1) = part1(&input);
    println!("Part 1: {}", p1);

    let p2 = part2(g);
    println!("Part 2: {}", p2);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_real_input() {
        let input = aoclib::read_file_byte_matrix(aoclib::get_test_input_file!(9)).unwrap();
        let input = input.map(|&x| x.try_into().unwrap());

        let (g, p1) = part1(&input);
        assert_eq!(p1, 8013614396);

        let p2 = part2(g);
        assert_eq!(p2, 8745620588);
    }
}
