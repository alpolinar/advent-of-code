use std::collections::HashMap;
use std::error::Error;
use std::fs;

fn product(input: &[(u64, usize)]) -> u128 {
    input.iter().map(|&(id, _count)| u128::from(id)).product()
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input/input.txt")?;

    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let id: u64 = line.parse()?;
        *counts.entry(id).or_insert(0) += 1;
    }

    println!("Read {} bytes", input.len());

    if counts.len() < 3 {
        eprintln!("There are not enough IDs.");
        return Ok(());
    }

    println!("{} IDs counted", counts.len());

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();

    ranked.sort_by_key(|entry| std::cmp::Reverse(entry.1));

    if ranked.len() > 3 && ranked[2].1 == ranked[3].1 {
        eprintln!(
            "Tie at 3rd place cutoff: IDs {} and {} both appear {} times.",
            ranked[2].0, ranked[3].0, ranked[2].1
        );
    }

    let top_three = &ranked[..3];
    let least_three = &ranked[ranked.len() - 3..];

    let part_one_answer = product(top_three);
    let part_two_answer = product(least_three);

    println!("Part one answer: {part_one_answer}");
    println!("Part two answer: {part_two_answer}");

    Ok(())
}
