use std::error::Error;
use std::fs;

fn part_one(input: &str, colors: &[char; 6]) -> Result<usize, Box<dyn Error>> {
    let mut total_distance = 0usize;
    let mut current_index = 0usize;

    for value in input.trim().chars() {
        let target_index = colors
            .iter()
            .position(|&color| color == value)
            .expect("unknown color in input");

        // Calculate forward steps to the candidate color, wrapping around the 6-color cycle.
        // From blue (current_index = 4) to green (candidate_index = 3).
        // (3 + 6 - 4) % 6 = 5
        // That means five steps forward: blue -> violet -> red -> orange -> yellow -> green.
        // If the result is 0, the candidate is the current color.
        let mut step_distance = (target_index + colors.len() - current_index) % colors.len();

        if step_distance == 0 {
            step_distance = 6;
        }

        total_distance += step_distance;
        current_index = target_index;
    }

    Ok(total_distance)
}

fn part_two(input: &str, colors: &[char; 6]) -> Result<usize, Box<dyn Error>> {
    let mut total_distance = 0usize;
    let mut current_index = 0usize;
    let mut remaining: Vec<char> = input.trim().chars().collect();

    while !remaining.is_empty() {
        let mut best: Option<(usize, usize)> = None;

        for (candidate_index, &candidate_color) in colors.iter().enumerate() {
            if !remaining.contains(&candidate_color) {
                continue;
            }

            // Calculate forward steps to the candidate color, wrapping around the 6-color cycle.
            // From blue (current_index = 4) to green (candidate_index = 3).
            // (3 + 6 - 4) % 6 = 5
            // That means five steps forward: blue -> violet -> red -> orange -> yellow -> green.
            // If the result is 0, the candidate is the current color.
            let around_the_loop = (candidate_index + colors.len() - current_index) % colors.len();

            let distance = if around_the_loop == 0 {
                colors.len()
            } else {
                around_the_loop
            };

            let is_better = match best {
                None => true,
                Some((_, best_distance)) => distance > best_distance,
            };

            if is_better {
                best = Some((candidate_index, distance))
            }
        }

        let (chosen_index, first_distance) = best.expect("remaining is not empty");
        let chosen_color = colors[chosen_index];

        let occurrences = remaining
            .iter()
            .filter(|&&color| color == chosen_color)
            .count();

        total_distance += first_distance + (occurrences - 1) * 6;

        remaining.retain(|&color| color != chosen_color);

        current_index = chosen_index;
    }

    Ok(total_distance)
}

fn main() -> Result<(), Box<dyn Error>> {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let input = fs::read_to_string("input/input.txt")?;

    let part_one_answer = part_one(&input, &colors)?;
    let part_two_answer = part_two(&input, &colors)?;

    println!("Part one distance: {part_one_answer}");
    println!("Part two distance: {part_two_answer}");

    Ok(())
}
