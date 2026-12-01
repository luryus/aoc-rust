use std::io;
use itertools::Itertools;


fn run(input: &[usize]) -> (usize, usize) {
    let ordered: Vec<_> = input.iter().copied().counts()
        .into_iter()
        .sorted_by_key(|(_, c)| *c)
        .map(|(n, _)| n)
        .collect();

    (ordered.iter().rev().take(3).product(), ordered.iter().take(3).product())
}

fn main() -> io::Result<()> {
    let input = aoclib::read_input_ints(false)?;

    let (p1, p2) = run(&input);
    println!("Part 1: {}", p1);
    println!("Part 2: {}", p2);

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_real_input() {
        let input = aoclib::read_ints_from_file(aoclib::get_test_input_file!(1), false).unwrap();

        let (p1, p2) = run(&input);
        assert_eq!(p1, 134626765);
        assert_eq!(p2, 220355787);
    }
}
