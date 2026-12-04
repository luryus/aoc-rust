use std::io;
use itertools::Itertools;

fn part1(input: &[String]) -> usize {
    input.iter()
        .map(|l| {
            'size_loop: for s in 1..l.len() {
                for g in 0..=s {
                    if !l.bytes().skip(g).step_by(s).filter(|c| *c != b'?').all_equal() {
                        continue 'size_loop
                    }
                }
                return s
            }
            l.len()      
        })
        .sum()
}


fn part2(input: &Vec<String>) -> usize {
    let barcode = input.join("");
    part1(&[barcode])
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
        let input = aoclib::read_file_lines(aoclib::get_test_input_file!(4)).unwrap();

        let p1 = part1(&input);
        assert_eq!(p1, 7897);

        let p2 = part2(&input);
        assert_eq!(p2, 1589);
    }
}
