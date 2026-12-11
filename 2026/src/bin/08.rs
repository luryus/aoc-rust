use std::{borrow::Cow, io};
use itertools::Itertools;

fn part1(input: &Vec<String>) -> String {
    let seed = input[0].split_once(" ").unwrap().1;
    let pw_start: usize = aoclib::read_ints_from_string(&input[1], false)[0];
    let pw_len: usize = aoclib::read_ints_from_string(&input[2], false)[0];

    let mut pw: Vec<_> = seed.bytes().collect();
    for i in 1.. {
        if pw.len() >= pw_start + pw_len {
            break
        }

        let x: Vec<_> = pw[(i-1)..(i-1+i)].iter().rev().copied().collect();
        pw.extend_from_slice(&x);
    }

    String::from_utf8_lossy(&pw[pw_start-1..(pw_start-1+pw_len)]).into_owned()
}


fn part2(input: &Vec<String>) -> String {
    let seed = input[0].split_once(" ").unwrap().1;
    let pw_start: usize = aoclib::read_ints_from_string(&input[1], false)[0];
    let pw_len: usize = aoclib::read_ints_from_string(&input[2], false)[0];

    const EXTRA: usize = 100000000000000;
    let pw_start = pw_start + EXTRA;

    let mut pw = vec![];
    for i in pw_start-1..(pw_start-1+pw_len) {
        let p = folded_pos(seed.len(), i);
        pw.push(seed.as_bytes()[p]);
    }

    return String::from_utf8_lossy(&pw).into_owned();

    fn folded_pos(seed_len: usize, pos: usize) -> usize {
        if pos < seed_len {
            return pos;
        }
        // Find how many rounds are needed to cover the pos
        // S = x(1 + x)/2 => 2S = x + x^2 => x^2+x -2S = 0;
        // x = (-1 + sqrt(1+4*1*2s))/2
        let s = (pos - seed_len + 1) as f64;
        let rounds = ((-1f64 + (1f64 + 8f64*s).sqrt())/2f64).ceil() as u128;


        // Offset in that round
        let round_start = ((rounds-1)*rounds/2) as usize;
        let offset = pos - seed_len - round_start;

        //println!("Pos: {pos}, Rounds {rounds}, offset {offset}");
        folded_pos(seed_len, rounds as usize - 1 + rounds as usize - 1 - offset)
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
        let input = aoclib::read_file_lines(aoclib::get_test_input_file!(8)).unwrap();

        let p1 = part1(&input);
        assert_eq!(p1, "mfbscpmknbskmfbs");

        let p2 = part2(&input);
        assert_eq!(p2, "kcpmmksbnkcpbfmb");
    }
}
