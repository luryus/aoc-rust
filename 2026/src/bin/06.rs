use aoclib::coord2::Coord2;
use arrayvec::ArrayVec;
use itertools::Itertools;
use ndarray::Array2;
use num_integer::Roots;
use std::{collections::HashMap, io};

type ConnectionMap = HashMap<u16, ArrayVec<u16, 4>>;

fn build_connections(input: &Vec<String>) -> ConnectionMap {
    let mut connections: ConnectionMap = HashMap::default();
    for l in input {
        let nums = aoclib::read_ints_from_string(l, false);

        connections
            .entry(nums[0])
            .and_modify(|s| s.extend(nums[1..].iter().copied()))
            .or_insert_with(|| nums[1..].iter().copied().collect());

        for n in &nums[1..] {
            connections
                .entry(*n)
                .and_modify(|s| {
                    s.push(nums[0]);
                })
                .or_insert_with(|| std::iter::once(nums[0]).collect());
        }
    }

    connections
}

fn fill_grid(connections: &ConnectionMap) -> (Array2<u16>, Coord2<isize>) {
    let side = connections.len().sqrt();
    let mut grid = Array2::<u16>::zeros((side, side));

    // Find a corner to start from
    let corner_id = *connections.iter().find(|(_, n)| n.len() == 2).unwrap().0;

    grid[(0, 0)] = corner_id;
    grid[(0, 1)] = *connections.get(&corner_id).unwrap().iter().next().unwrap();

    fill_side(connections, false, &mut grid, (0, 1));

    for y in 1..(side - 1) {
        for x in 1..(side - 1) {
            let p = (y, x);
            let n1_set = connections.get(&grid[(y - 1, x)]).unwrap();
            let n2_set = connections.get(&grid[(y, x - 1)]).unwrap();
            let wrong = &grid[(y - 1, x - 1)];
            let new_id = n1_set
                .iter()
                .filter(|i| *i != wrong && n2_set.contains(i))
                .exactly_one()
                .unwrap();
            grid[p] = *new_id;
        }
    }

    assert!(grid.iter().contains(&1));

    let (c1, c2, c3) = if side == 3 {
        let c1: Coord2 = (11, 20).into();
        let c2: Coord2 = (10, 22).into();
        let c3: Coord2 = (12, 20).into();
        (c1, c2, c3)
    } else {
        let c1: Coord2 = (47, 30).into();
        let c2: Coord2 = (29, 59).into();
        let c3: Coord2 = (56, 35).into();
        (c1, c2, c3)
    };

    for _ in 0..2 {
        for _ in 0..4 {
            let pos1 = grid.indexed_iter().find(|(_, v)| **v == 1).unwrap().0;
            let d = Coord2::from(pos1).signed_sub(c1);
            if let Some(pos2) = c2.checked_add_with_upper(d, grid.dim()) {
                if grid[pos2] == 2 {
                    assert_eq!(grid[c3.checked_add_with_upper(d, grid.dim()).unwrap()], 3);
                    assert_eq!(grid[c3.checked_add_with_upper(d, grid.dim()).unwrap()], 3);
                    assert_eq!(grid[c3.checked_add_with_upper(d, grid.dim()).unwrap()], 3);
                    return (grid.into_owned(), d);
                }
            }
            grid.reverse_axes();
            grid.invert_axis(ndarray::Axis(0));
        }

        grid.reverse_axes();
    }

    unreachable!();

    fn fill_side(
        connections: &ConnectionMap,
        vertical: bool,
        grid: &mut Array2<u16>,
        pos: (usize, usize),
    ) {
        let side = grid.dim().0;
        let id = grid[pos];
        if pos == (1, 0) {
            return;
        }
        let is_corner = (pos.0 == side - 1 && (pos.1 == side - 1 || pos.1 == 0))
            || (pos.0 == 0 && pos.1 == side - 1);
        let (n1, n2) = match (is_corner, vertical) {
            (false, false) => ((pos.0, pos.1 - 1), (pos.0, pos.1 + 1)),
            (false, true) => ((pos.0 - 1, pos.1), (pos.0 + 1, pos.1)),
            (true, true) => ((pos.0 - 1, pos.1), (pos.0, pos.1 - 1)),
            (true, false) if pos.0 == 0 => ((1, pos.1), (0, pos.1 - 1)),
            (true, false) => ((pos.0 - 1, 0), (pos.0, 1)),
        };

        let neighb_ids: [u16; 2] = connections
            .get(&id)
            .unwrap()
            .iter()
            .filter(|x| connections.get(x).unwrap().len() < 4)
            .copied()
            .collect_array()
            .unwrap();

        let id1 = grid[n1];
        let id2 = grid[n2];
        let new_id = neighb_ids
            .into_iter()
            .find(|&i| id1 != i && id2 != i)
            .unwrap();
        let new_pos = if id1 == 0 { n1 } else { n2 };

        grid[new_pos] = new_id;

        fill_side(connections, vertical ^ is_corner, grid, new_pos);
    }
}

fn part1(grid: &Array2<u16>) -> u16 {
    let d = grid.dim().0 / 2;
    grid[(d, d)]
}

fn part2(g: &Array2<u16>, d: Coord2<isize>) -> String {
    let target = if g.dim().0 == 3 { 7 } else { 2026 };
    let pos = g.indexed_iter().find(|(_, v)| **v == target).unwrap().0;
    let pos = (pos.0 as isize - d.y, pos.1 as isize - d.x);
    format!("{},{}", pos.0, pos.1)
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_lines()?;
    let conns = build_connections(&input);
    let (g, d) = fill_grid(&conns);

    let p1 = part1(&g);
    println!("Part 1: {}", p1);

    let p2 = part2(&g, d);
    println!("Part 2: {}", p2);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_real_input() {
        let input = aoclib::read_file_lines(aoclib::get_test_input_file!(6)).unwrap();
        let conns = build_connections(&input);
        let (g, d) = fill_grid(&conns);

        let p1 = part1(&g);
        assert_eq!(p1, 600);

        let p2 = part2(&g, d);
        assert_eq!(p2, "44,52");
    }
}
