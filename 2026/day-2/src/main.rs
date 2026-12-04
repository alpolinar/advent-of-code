use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let mut total_distance = 0usize;
    let mut current_index = 0usize;
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let input = fs::read_to_string("input/input.txt")?;

    println!("Read {} bytes", input.len());

    for value in input.trim().chars() {
        let target_index = colors
            .iter()
            .position(|&color| color == value)
            .expect("unknown color in input");

        let mut step_distance = (target_index + 6 - current_index) % 6;

        if step_distance == 0 {
            step_distance = 6;
        }

        total_distance += step_distance;
        current_index = target_index;
    }

    println!("Total distance: {total_distance}");

    Ok(())
}
