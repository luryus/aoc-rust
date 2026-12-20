use aoclib::coord2::Coord2;
use ndarray::Array2;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
};

#[derive(Debug)]
struct Path(Coord2<isize>, Coord2<isize>, usize);
#[derive(Debug)]
struct Path2(
    Coord2<isize>,
    Coord2<isize>,
    Coord2<usize>,
    Coord2<usize>,
    usize,
);

fn find_paths_mundane(g: &Array2<u8>) -> Vec<Path> {
    let (h, w) = g.dim();
    let eps: [Coord2; 4] = [
        (0, w / 2).into(),
        (h / 2, 0).into(),
        (h - 1, w / 2).into(),
        (h / 2, w - 1).into(),
    ];
    let dirs: [Coord2<isize>; 4] = [Coord2::UP, Coord2::LEFT, Coord2::DOWN, Coord2::RIGHT];

    let mut res = vec![];
    for (ep, dir) in eps.iter().zip(dirs.iter()) {
        let mut q = VecDeque::new();
        let mut visited = HashSet::new();
        q.push_back((*ep, 0));
        while let Some((c, d)) = q.pop_front() {
            if !visited.insert(c) {
                continue;
            }

            if &c != ep {
                for i in 0..4 {
                    if eps[i] == c {
                        res.push(Path(*dir, dirs[i], d));
                        break;
                    }
                }
            }

            for di in dirs {
                let Some(cc) = c.checked_add_with_upper(di, g.dim()) else {
                    continue;
                };
                if g[cc] != b'#' {
                    q.push_back((cc, d + 1));
                }
            }
        }
    }

    res
}

fn find_paths_rec(
    g: &Array2<u8>,
    d: u8,
    mundane_paths: &HashMap<u8, Vec<Path>>,
    rec_paths: &HashMap<(u8, u8), Vec<Path2>>,
) -> Vec<Path2> {
    let (h, w) = g.dim();

    let start_points = (0..w)
        .map(|x| (0, x, Coord2::UP))
        .chain((0..w).map(|x| (h - 1, x, Coord2::DOWN)))
        .chain((0..h).map(|y| (y, 0, Coord2::LEFT)))
        .chain((0..h).map(|y| (y, w - 1, Coord2::RIGHT)));

    let mut all_paths = vec![];

    if d == 8 {
        for (y, x, dir) in start_points {
            let c = Coord2::from((y, x));

            let mut q = VecDeque::new();
            let mut visited = HashSet::new();
            q.push_back((c, 0, dir));
            while let Some((ci, di, diri)) = q.pop_front() {
                if !visited.insert(ci) {
                    continue;
                }
                let cc = g[ci];
                let paths = mundane_paths[&cc].iter().filter(|p| p.0 == diri);
                for Path(_, to_dir, pd) in paths {
                    let Some(nc) = ci.checked_add_with_upper(*to_dir, (h, w)) else {
                        all_paths.push(Path2(dir, *to_dir, c, ci, di + pd));
                        continue;
                    };
                    let next_from_dir = (-to_dir.y, -to_dir.x).into();
                    if mundane_paths[&g[nc]].iter().any(|p| p.0 == next_from_dir) {
                        q.push_back((nc, di + pd + 1, next_from_dir));
                    }
                }
            }
        }
    } else {
        for (y, x, dir) in start_points {
            let c = Coord2::from((y, x));

            let mut q = VecDeque::new();
            let mut visited = HashSet::new();
            q.push_back((c, 0, dir, None));
            while let Some((ci, di, diri, path_start_coord)) = q.pop_front() {
                if !visited.insert(ci) {
                    continue;
                }
                let cc = g[ci];
                let paths = rec_paths[&(cc, d + 1)].iter().filter(|p| p.0 == diri);
                for Path2(_, to_dir, from_coord, to_coord, pd) in paths {
                    let Some(nc) = ci.checked_add_with_upper(*to_dir, (h, w)) else {
                        let next_layer_size = h.pow((8 - d) as u32);
                        let start_offset =
                            Coord2::from((c.y * next_layer_size, c.x * next_layer_size));
                        let end_offset =
                            Coord2::from((ci.y * next_layer_size, ci.x * next_layer_size));
                        all_paths.push(Path2(
                            dir,
                            *to_dir,
                            start_offset + path_start_coord.unwrap(),
                            end_offset + *to_coord,
                            di + pd,
                        ));
                        continue;
                    };

                    let next_from_dir = (-to_dir.y, -to_dir.x).into();
                    if rec_paths[&(g[nc], d + 1)].iter().any(|p| {
                        p.0 == next_from_dir
                            && (next_from_dir.y != 0 || p.2.y == to_coord.y)
                            && (next_from_dir.x != 0 || p.2.x == to_coord.x)
                    }) {
                        q.push_back((
                            nc,
                            di + pd + 1,
                            next_from_dir,
                            path_start_coord.or_else(|| Some(*from_coord)),
                        ));
                    }
                }
            }
        }
    }

    all_paths
}

fn part1(input: &HashMap<u8, (Array2<u8>, Array2<u8>)>) -> usize {
    let mundane_paths: HashMap<_, _> = input
        .iter()
        .map(|(k, (_, mund))| (*k, find_paths_mundane(&mund)))
        .collect();

    let mut rec_paths = HashMap::default();

    for i in (1..=8).rev() {
        for (k, (g, _)) in input {
            let p = find_paths_rec(g, i, &mundane_paths, &rec_paths);
            rec_paths.insert((*k, i), p);
        }
    }

    let x = find_paths_rec(&input[&b'T'].0, 0, &mundane_paths, &rec_paths);
    x.into_iter().next().unwrap().4
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_string()?;
    let rooms = parse_input(input);

    let p1 = part1(&rooms);
    println!("Part 1: {}", p1);

    Ok(())
}

fn parse_input(input: String) -> HashMap<u8, (Array2<u8>, Array2<u8>)> {
    let mut res: HashMap<u8, (Array2<u8>, Array2<u8>)> = Default::default();
    for room in input.split("\n\n\n") {
        let room_parts: Vec<_> = room.split("\n\n").collect();
        let room_id = room_parts[0].as_bytes()[6];
        let rec = aoclib::read_string_byte_matrix(room_parts[1]).unwrap();
        let mund = aoclib::read_string_byte_matrix(room_parts[2]).unwrap();
        res.insert(room_id, (rec, mund));
    }

    res
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_real_input() {
        let input = std::fs::read_to_string(aoclib::get_test_input_file!(12)).unwrap();
        let rooms = parse_input(input);

        let p1 = part1(&rooms);
        assert_eq!(p1, 975593185626494);
    }
}
