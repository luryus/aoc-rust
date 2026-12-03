use std::io;
use itertools::Itertools;

fn part1(input: &str) -> usize {
    const PAT: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    std::iter::once(0).chain(input.trim().chars().map(|c| PAT.iter().position(|cc| cc == &c).unwrap()))
        .tuple_windows()
        .map(|(a, b)| {
            let d = b.checked_sub(a).unwrap_or(b + 6 - a);
            if d == 0 { 6 } else { d }
        })
        .sum()
}


fn part2(input: &str) -> usize {
    const PAT: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let char_counts = std::iter::once(0).chain(input.trim().chars().map(|c| PAT.iter().position(|cc| cc == &c).unwrap()))
        .counts();

    // Distance comes from repeated chars plus transitions between
    let repeat_distance: usize = char_counts.values().map(|c| c.saturating_sub(1) * 6).sum();
    // Starts at r => if there's r in input the first transition is free
    let mut transition_distances = 0;
    for i in (1..=6).rev() {
        if i != 6 && !char_counts.contains_key(&i) {
            continue
        }
        for j in (1..=(i - 1)).rev() {
            if char_counts.contains_key(&j) {
                transition_distances += 6 + j - i;
                break;
            }
        }
    }
    repeat_distance + transition_distances
        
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
        let input = std::fs::read_to_string(aoclib::get_test_input_file!(2)).unwrap();

        let p1 = part1(&input);
        assert_eq!(p1, 3960);

        let p2 = part2(&input);
        assert_eq!(p2, 6445);
    }
}
