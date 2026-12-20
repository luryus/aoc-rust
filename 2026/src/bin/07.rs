use aoclib::coord2::Coord2;
use fraction::{ConstOne, ConstZero, GenericFraction};
use itertools::Itertools;
use ndarray::{Array2};
use std::{collections::HashMap, io, str::FromStr};

type F = GenericFraction<i32>;

#[derive(Clone, Debug, Eq)]
enum Instr {
    At(String, Coord2<i32>),
    From(String, String, Coord2<i32>),
    Between(String, String, String),
}

impl std::hash::Hash for Instr {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        core::mem::discriminant(self).hash(state);
    }
}

impl PartialEq for Instr {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::At(l0, l1), Self::At(r0, r1)) => l0 == r0 && l1 == r1,
            (Self::From(l0, l1, l2), Self::From(r0, r1, r2)) => l0 == r0 && l1 == r1 && l2 == r2,
            (Self::Between(l0, l1, l2), Self::Between(r0, r1, r2)) => {
                l0 == r0 && (l1 == r1 && l2 == r2) || (l1 == r2 && l2 == r1)
            }
            _ => false,
        }
    }
}

impl Instr {
    fn name(&self) -> &str {
        match self {
            Instr::At(n, _) => n,
            Instr::From(n, _, _) => n,
            Instr::Between(n, _, _) => n,
        }
    }

    fn try_resolve(
        &self,
        instructions: &HashMap<String, Vec<Instr>>,
        cache: &mut HashMap<String, Coord2<i32>>,
        depth_limit: usize,
    ) -> Option<Coord2<i32>> {
        if let Some(c) = cache.get(self.name()) {
            return Some(*c);
        }

        if depth_limit == 0 {
            return None;
        }

        return match self {
            Instr::At(name, c) => {
                cache.insert(name.clone(), *c);
                Some(*c)
            }
            Instr::From(name, other, d) => {
                let other_i = instructions
                    .get(other)
                    .unwrap_or_else(|| panic!("{other} not found"));
                if let Some(other_c) = resolve_any(other_i, instructions, cache, depth_limit) {
                    let c = other_c + *d;
                    cache.insert(name.clone(), c);
                    Some(c)
                } else {
                    None
                }
            }
            Instr::Between(name, a, b) => {
                let a_i = instructions.get(a).unwrap();
                let b_i = instructions.get(b).unwrap();
                if let Some(ac) = resolve_any(a_i, instructions, cache, depth_limit)
                    && let Some(bc) = resolve_any(b_i, instructions, cache, depth_limit)
                {
                    let cy = (bc.y - ac.y) / 2 + ac.y;
                    let cx = (bc.x - ac.x) / 2 + ac.x;
                    let c = (cy, cx).into();

                    cache.insert(name.clone(), c);
                    Some(c)
                } else {
                    None
                }
            }
        };

        fn resolve_any(
            is: &[Instr],
            instructions: &HashMap<String, Vec<Instr>>,
            cache: &mut HashMap<String, Coord2<i32>>,
            depth_limit: usize,
        ) -> Option<Coord2<i32>> {
            for i in is {
                if let Some(c) = i.try_resolve(instructions, cache, depth_limit - 1) {
                    return Some(c);
                }
            }
            None
        }
    }

    fn names(&self) -> Vec<&str> {
        match self {
            Instr::At(n, _) => vec![n],
            Instr::From(n, a, _) => vec![n, a],
            Instr::Between(n, a, b) => vec![n, a, b],
        }
    }
}

impl FromStr for Instr {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("is at") {
            let nums = aoclib::read_ints_from_string(s, true);
            let name = s.split_once(" ").unwrap().0;
            Ok(Instr::At(name.to_owned(), (nums[0], nums[1]).into()))
        } else if s.contains("between") {
            let parts: Vec<_> = s.split_ascii_whitespace().collect();
            let name = parts[0].to_owned();
            let a = parts[3].to_owned();
            let b = parts[5].to_owned();
            Ok(Instr::Between(name, a, b))
        } else if s.contains("from") {
            let nums = aoclib::read_ints_from_string(s, true);
            let parts: Vec<_> = s.split_ascii_whitespace().collect();
            let name = parts[0].to_owned();
            let a = parts[4].to_owned();
            Ok(Instr::From(name, a, (nums[0], nums[1]).into()))
        } else {
            Err("Invalid input".to_owned())
        }
    }
}

fn part1(input: &HashMap<String, Vec<Instr>>) -> String {
    let coord = input.get("SHOVEL").unwrap()[0]
        .try_resolve(input, &mut Default::default(), usize::MAX)
        .unwrap();
    format!("{},{}", coord.y, coord.x)
}

fn part2(input: &HashMap<String, Vec<Instr>>) -> String {
    // Transform into a linear system
    let name_index: Vec<_> = std::iter::once("X")
        .chain(
            input
                .values()
                .flat_map(|v| v.iter().flat_map(|i| i.names()))
                .unique()
                .filter(|n| *n != "X"),
        )
        .collect();
    let w = name_index.len() + 1;
    let row_count = input.values().flatten().count();
    let mut x_mtx: Array2<F> = Array2::zeros((row_count, name_index.len() + 1));
    let mut y_mtx: Array2<F> = Array2::zeros((row_count, name_index.len() + 1));
    for (y, i) in input.values().flatten().enumerate() {
        match i {
            Instr::At(name, Coord2 { y: at_y, x: at_x }) => {
                let name_col = name_index.iter().find_position(|n| *n == name).unwrap().0;
                x_mtx[(y, name_col)] = F::ONE;
                x_mtx[(y, w - 1)] = (*at_x).into();
                y_mtx[(y, name_col)] = F::ONE;
                y_mtx[(y, w - 1)] = (*at_y).into();
            }
            Instr::From(name, other, Coord2 { y: fr_y, x: fr_x }) => {
                let name_col = name_index.iter().find_position(|n| *n == name).unwrap().0;
                let other_col = name_index.iter().find_position(|n| *n == other).unwrap().0;
                x_mtx[(y, name_col)] = F::ONE;
                x_mtx[(y, other_col)] = -F::ONE;
                x_mtx[(y, w - 1)] = (*fr_x).into();
                y_mtx[(y, name_col)] = F::ONE;
                y_mtx[(y, other_col)] = -F::ONE;
                y_mtx[(y, w - 1)] = (*fr_y).into();
            }
            Instr::Between(name, a, b) => {
                let name_col = name_index.iter().find_position(|n| *n == name).unwrap().0;
                let a_col = name_index.iter().find_position(|n| *n == a).unwrap().0;
                let b_col = name_index.iter().find_position(|n| *n == b).unwrap().0;
                x_mtx[(y, name_col)] = -F::ONE;
                x_mtx[(y, a_col)] = F::new(1, 2);
                x_mtx[(y, b_col)] = F::new(1, 2);
                y_mtx[(y, name_col)] = -F::ONE;
                y_mtx[(y, a_col)] = F::new(1, 2);
                y_mtx[(y, b_col)] = F::new(1, 2);
            }
        }
    }

    solve(&mut x_mtx);
    solve(&mut y_mtx);

    format!("{},{}", y_mtx[(0, w - 1)], x_mtx[(0, w - 1)])
}

fn solve(mtx: &mut Array2<F>) {
    let (h, w) = mtx.dim();
    // Transform to row echelon
    let mut row = 0;
    let mut col = 0;
    while row < h && col < w - 1 {
        // Find row with max value in column col
        let column = mtx.column(col);
        let Some(pivot_row) = column
            .indexed_iter()
            .skip(row)
            .max_by_key(|(_, x)| x.abs())
            .filter(|(_, x)| **x != F::ZERO)
        else {
            col += 1;
            continue;
        };

        let pivot_row_idx = pivot_row.0;
        let mul = mtx[(pivot_row_idx, col)];
        if pivot_row_idx == row {
            mtx.row_mut(row).map_inplace(|n| *n /= mul);
        } else {
            let pivot_row = mtx.row(pivot_row_idx).map(|n| n / mul);
            let r_row = mtx.row(row).to_owned();
            mtx.row_mut(row).assign(&pivot_row);
            mtx.row_mut(pivot_row_idx).assign(&r_row);
        }

        for y in 0..h {
            if y == row {
                continue;
            }

            if mtx[(y, col)] != F::ZERO {
                let f = mtx[(y, col)];
                let r = mtx.row(row).map(|n| *n * f);
                *mtx.row_mut(y) -= &r;
            }
        }

        row += 1;
        col += 1;
    }
}

fn read_input(lines: &[String]) -> HashMap<String, Vec<Instr>> {
    lines
        .iter()
        .map(|l| l.parse().unwrap())
        .map(|i: Instr| (i.name().to_owned(), i))
        .into_group_map()
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_lines()?;
    let input = read_input(&input);

    let p1 = part1(&input);
    println!("Part 1: {}", p1);

    let p2 = part2(&input);
    println!("Part 2: {}", p2);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_real_input() {
        let input = aoclib::read_file_lines(aoclib::get_test_input_file!(7)).unwrap();
        let input = read_input(&input);
        
        let p1 = part1(&input);
        assert_eq!(p1, "19621,15815");

        let p2 = part2(&input);
        assert_eq!(p2, "18190,16368");
    }
}
