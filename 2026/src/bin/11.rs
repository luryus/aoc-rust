use itertools::Itertools;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use std::{
    io, num::ParseIntError, str::FromStr,
};

#[derive(Debug)]
enum Instruction {
    Add(i64),
    Sub(i64),
    AddIf(i64, char, i64),
    SubIf(i64, char, i64),
}

impl FromStr for Instruction {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<_> = s.split_ascii_whitespace().collect();
        match parts.as_slice() {
            &[_, _, _, "+", operand] => Ok(Self::Add(operand.parse()?)),
            &[_, _, operand, "-", _] => Ok(Self::Sub(operand.parse()?)),
            &[_, _, _, "+", operand, _, _, cmp, cmp_val] => Ok(Self::AddIf(
                operand.parse()?,
                cmp.chars().next().unwrap(),
                cmp_val.parse()?,
            )),
            &[_, _, operand, "-", _, _, _, cmp, cmp_val] => Ok(Self::SubIf(
                operand.parse()?,
                cmp.chars().next().unwrap(),
                cmp_val.parse()?,
            )),
            _ => unreachable!(),
        }
    }
}

fn part1(input: &Vec<String>) -> i64 {
    let mut acc = 2026;
    for l in input {
        let ins: Instruction = l.parse().unwrap();
        match ins {
            Instruction::Add(a) => acc += a,
            Instruction::Sub(s) => acc = s - acc,
            Instruction::AddIf(a, '<', c) if acc < c => acc += a,
            Instruction::AddIf(a, '>', c) if acc > c => acc += a,
            Instruction::SubIf(s, '<', c) if acc < c => acc = s - acc,
            Instruction::SubIf(s, '>', c) if acc > c => acc = s - acc,
            _ => {}
        }
    }
    acc
}

fn part2(input: &Vec<String>) -> usize {
    let ins: Vec<_> = input.iter().map(|l| l.parse().unwrap()).collect();

    let mut ranges = vec![(2026, 2026i64)];
    for i in ins.iter().rev() {
        match i {
            Instruction::Add(a) => {
                ranges = ranges
                    .into_par_iter()
                    .map(|r| {
                        let (x, y) = r;
                        ((x - a), (y - a))
                    })
                    .collect();
            }
            Instruction::Sub(s) => {
                ranges = ranges
                    .into_par_iter()
                    .map(|r| {
                        let (x, y) = r;
                        ((s - y),(s - x))
                    })
                    .collect();
            }
            Instruction::AddIf(a, '<', c) => {
                ranges = ranges
                    .into_par_iter()
                    .flat_map(|r| {
                        let (x, y) = r;
                        let (sx, sy) = (x - a, y - a);
                        let unchanged = (*c.max(&x), y);
                        let changed = (sx, ((*c - 1).min(sy)));
                        merge(unchanged, changed)
                    })
                    .collect();
            }
            Instruction::AddIf(a, '>', c) => {
                ranges = ranges
                    .into_par_iter()
                    .flat_map(|r| {
                        let (x, y) = r;
                        let (sx, sy) = (x - a, y - a);
                        let unchanged = (x, (*c).min(y));
                        let changed = ((*c+1).max(sx), sy);
                        merge(unchanged, changed)
                    })
                    .collect();
            }
            Instruction::SubIf(s, '<', c) => {
                ranges = ranges
                    .into_par_iter()
                    .flat_map(|r| {
                        let (x, y) = r;
                        let (sx, sy) = (s - y, s - x);
                        let unchanged = (*c.max(&x), y);
                        let changed = (sx, ((*c - 1).min(sy)));
                        merge(unchanged, changed)
                    })
                    .collect();
            }
            Instruction::SubIf(s, '>', c) => {
                ranges = ranges
                    .into_par_iter()
                    .flat_map(|r| {
                        let (x, y) = r;
                        let (sx, sy) = (s - y, s - x);
                        let unchanged = (x,  (*c).min(y));
                        let changed = ((*c+1).max(sx), sy);
                        merge(unchanged, changed)
                    })
                    .collect();
            }
            _ => unreachable!(),
        };

        ranges.sort();
        let mut dirty = true;
        while dirty && ranges.len() > 1 {
            dirty = false;
            let last = if ranges.len() % 2 == 1 { ranges.last().cloned() } else { None };
            let mut new_ranges: Vec<_> = ranges.iter().tuples().flat_map(|(a, b)| merge(a.clone(), b.clone())).collect();
            if let Some(l) = last {
                new_ranges.push(l);
            }
            if new_ranges.len() < ranges.len() {
                dirty = true;
                ranges = new_ranges;
            }
        }
    }

    ranges.into_iter().map(|(rx, ry)| ry - rx + 1).sum::<i64>() as usize
}

fn merge(
    unchanged: (i64, i64),
    changed: (i64, i64),
) -> Vec<(i64, i64)> {
    let (ux, uy) = unchanged;
    let (cx, cy) = changed;
    let touching = uy.min(cy).abs_diff(cx.max(ux)) == 1;
    if touching {
        vec![(ux.min(cx), uy.max(cy))]
    } else {
        [unchanged, changed]
            .into_iter()
            .filter(|(rx, ry)| ry >= rx)
            .collect()
    }
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_lines()?;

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
        let input = aoclib::read_file_lines(aoclib::get_test_input_file!(11)).unwrap();

        let p1 = part1(&input);
        assert_eq!(p1, 15206733);

        let p2 = part2(&input);
        assert_eq!(p2, 134650287810228);
    }
}
