use std::io;
use ndarray::Array2;

fn part1(input: &Array2<char>) -> usize {
    let (h, w) = input.dim();

    let mut count = 0;
    for y in 0..h {
        for x in 0..w {
            if input[(y, x)] == '#' {
                for d in 1..(h-y).min(w-x) {
                    if input[(y + d, x)] == '#' && input[(y, x + d)] == '#' && input[(y + d, x + d)] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}


fn part2(input: &Array2<char>) -> usize {
    let (h, w) = input.dim();

    let mut count = 0;
    for y in 0..(h-1) {
        for x in 0..(w-1) {
            if input[(y, x)] != '#' {
                continue;
            }
            for d1 in 1..(w-x) {
                for d2 in 0..(h - y) {
                    if d2 > x || d2 > x + d1 || y + d1 + d2 >= h {
                        continue;
                    }
                    if input[(y + d2, x + d1)] == '#' && input[(y + d1 + d2, x + d1 - d2)] == '#' && input[(y + d1, x - d2)] == '#' {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_char_matrix()?;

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
        let input = aoclib::read_file_char_matrix(aoclib::get_test_input_file!(3)).unwrap();

        let p1 = part1(&input);
        assert_eq!(p1, 306);

        let p2 = part2(&input);
        assert_eq!(p2, 1254);
    }
}
