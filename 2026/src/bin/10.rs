use aoclib::coord2::Coord2;
use itertools::Itertools;
use ndarray::Array2;
use std::{
    collections::{BinaryHeap, HashMap, HashSet, VecDeque}, io,
};

fn robot_shortest_path(r: Coord2, g: &Array2<u8>) -> usize {
    let mut q = VecDeque::new();
    let mut visited = HashSet::new();
    q.push_back((Coord2::from(r), 0));
    while let Some((c, d)) = q.pop_front() {
        if !visited.insert(c) {
            continue;
        }
        if g[c] == b'S' {
            return d;
        }
        for x in [Coord2::UP, Coord2::DOWN, Coord2::RIGHT, Coord2::LEFT] {
            let nc = c.strict_add_signed(x);
            if g[nc] != b'#' {
                q.push_back((nc, d + 1));
            }
        }
    }

    unreachable!("No path found")
}

fn find_steps(g: &Array2<u8>) -> usize {
    let mut g = g.clone();
    let mut robots = vec![];
    for (c, v) in g.indexed_iter_mut() {
        if *v == b'@' {
            robots.push(c);
            *v = b'.';
        }
    }

    robots.into_iter().map(|r| robot_shortest_path(r.into(), &g)).sum()

}

#[derive(Debug, PartialEq, Eq)]
struct AStarState {
    depth: usize,
    robots: Vec<Coord2>,
    heuristic_dist: usize
}

impl PartialOrd for AStarState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AStarState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let a = self.depth + self.heuristic_dist;
        let b = other.depth + other.heuristic_dist;
        a.cmp(&b).reverse()
    }
}

fn new_state(depth: usize, robots: Vec<Coord2>, g: &Array2<u8>, shortest_path_cache: &mut HashMap<Coord2, usize>) -> AStarState {
    let heur = robots.iter().map(|c| {
        let sp = shortest_path_cache.entry(*c).or_insert_with(|| {
            robot_shortest_path(*c, g)
        });
        *sp
    }).max().unwrap();

    AStarState { depth, robots, heuristic_dist: heur }
}

fn move_robot(r: Coord2, dir: Coord2<isize>, g: &Array2<u8>) -> Coord2 {
    let nc = r.strict_add_signed(dir);
    if g[nc] != b'#' {
        nc
    } else{
        r
    }
}

fn find_steps_broadcast(g: &Array2<u8>) -> usize {
    let mut g = g.clone();
    let mut robots = vec![];
    for (c, v) in g.indexed_iter_mut() {
        if *v == b'@' {
            robots.push(Coord2::from(c));
            *v = b'.';
        }
    }
    let mut q = BinaryHeap::new();
    let mut shortest_path_cache = Default::default();
    q.push(new_state(0, robots, &g, &mut shortest_path_cache));
    let mut visited = HashSet::new();

    while let Some(AStarState { depth, robots, heuristic_dist: _ }) = q.pop() {
        if !visited.insert(robots.clone()) {
            continue;
        }
        if robots.iter().all(|r| g[*r] == b'S') {
            return depth;
        }
        for x in [Coord2::UP, Coord2::DOWN, Coord2::RIGHT, Coord2::LEFT] {
            let new_robots = robots.iter().map(|r| move_robot(*r, x, &g)).collect();
            if new_robots != robots && !visited.contains(&new_robots) {
                q.push(new_state(depth + 1, new_robots, &g, &mut shortest_path_cache));
            }
        }
    }

    unreachable!()
}

fn part1(input: &Vec<Array2<u8>>) -> usize {
    input.iter().map(|g| find_steps(g)).product()
}

fn part2(input: &Vec<Array2<u8>>) -> usize {
    input.iter().map(|g| find_steps_broadcast(g)).product()
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_string()?;
    let input = parse_input(input)?;

    let p1 = part1(&input);
    println!("Part 1: {}", p1);

    let p2 = part2(&input);
    println!("Part 2: {}", p2);

    Ok(())
}

fn parse_input(input: String) -> io::Result<Vec<Array2<u8>>> {
    let mut res = vec![];
    for part in input.split("\n\n") {
        let mtx = aoclib::read_string_byte_matrix(part)?;
        res.push(mtx);
    }
    Ok(res)
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_real_input() {
        let input = std::fs::read_to_string(aoclib::get_test_input_file!(10)).unwrap();
        let input = parse_input(input).unwrap();

        let p1 = part1(&input);
        assert_eq!(p1, 32170844160);

        let p2 = part2(&input);
        assert_eq!(p2, 730422000);
    }
}
