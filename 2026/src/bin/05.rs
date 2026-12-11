use std::{collections::{HashSet, VecDeque}, io, str::FromStr};

#[derive(Debug)]
enum Btn {
    Append(usize),
    Mul(usize),
    Div(usize),
    Subst(char, char),
    Oct,
    Bksp
}

impl FromStr for Btn {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if !s.starts_with('[') || !s.ends_with(']') {
            return Err(());
        }
        let s = &s[1..(s.len()-1)];
        let nums = aoclib::read_ints_from_string(s, false);
        if s.len() == 1 {
            Ok(Btn::Append(nums[0]))
        } else if s == "oct" {
            Ok(Btn::Oct)
        } else if s == "bksp" {
            Ok(Btn::Bksp)
        } else if s.starts_with('/') {
            Ok(Btn::Div(nums[0]))
        } else if s.starts_with('*') {
            Ok(Btn::Mul(nums[0]))
        } else if s.contains("->") {
            Ok(Btn::Subst(s.chars().next().unwrap(), s.chars().nth(3).unwrap()))
        } else {
            Err(())
        }

    }
}

impl Btn {
    fn apply(&self, val: usize, limit: bool) -> usize {
        let n = match self {
            Btn::Append(a) => val * 10 + a,
            Btn::Mul(m) => val * m,
            Btn::Div(d) => val / d,
            Btn::Subst(a, b) => {
                let s = format!("{val}");
                let r = b.to_string();
                s.replace(*a, &r).parse().unwrap()
            },
            Btn::Oct => {
                let s = format!("{:o}", val);
                s.parse().unwrap()
            },
            Btn::Bksp => val / 10,
        };
        if limit && n >= 10_000 {
            val
        } else {
            n
        }
    }
}


fn part1(input: &str) -> usize {
    let btns: Vec<Btn> = input.split_ascii_whitespace().map(|s| s.parse().unwrap()).collect();
    let mut states = HashSet::new();
    let mut q = VecDeque::default();
    q.push_back((1usize, 0usize));

    while let Some((depth, v)) = q.pop_front() {
        for b in &btns {
            let w = b.apply(v, false);
            if states.insert(w) && depth < 3 {
                q.push_back((depth + 1, w));
            }
        }  
    }

    states.iter().sum()
}


fn part2(input: &str) -> usize {
    let btns: Vec<Btn> = input.split_ascii_whitespace().map(|s| s.parse().unwrap()).collect();
    let mut states = HashSet::new();
    let mut q = VecDeque::default();
    q.push_back(0usize);

    while let Some(v) = q.pop_front() {
        for b in &btns {
            let w = b.apply(v, true);
            if v != w && states.insert(w) {
                q.push_back(w);
            }
        }  
    }

    states.iter().sum()
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_string()?;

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
        let input = std::fs::read_to_string(aoclib::get_test_input_file!(5)).unwrap();

        let p1 = part1(&input);
        assert_eq!(p1, 15355);

        let p2 = part2(&input);
        assert_eq!(p2, 43548514);
    }
}
