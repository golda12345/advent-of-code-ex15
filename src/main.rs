use std::collections::HashMap;

mod hash_steps;
mod lens_box;
mod parse_input;

fn first(file_path: &str) -> anyhow::Result<()> {
    let steps = parse_input::parse_steps_no_operation(file_path)?;
    println!("result is {}", hash_steps::calc_sum_hashes(&steps)?);

    Ok(())
}

fn second(file_path: &str) -> anyhow::Result<()> {
    let steps: Vec<parse_input::Command> = parse_input::parse_steps(file_path)?;

    let mut boxes: HashMap<u32, lens_box::Box> = HashMap::new();
    for step in steps {
        let chosen_box = boxes
            .entry(hash_steps::calc_hash(&step.label)?)
            .or_default();

        match step.operation {
            parse_input::Operation::Add => chosen_box.add_command(step),
            parse_input::Operation::Remove => {
                chosen_box.remove_command(step);
            }
        }
    }

    let mut result = 0;
    for (box_num, curr_box) in boxes {
        for (index, command) in curr_box.commands.iter().enumerate() {
            result += (1 + box_num) * (index + 1) as u32 * command.lens as u32;
        }
    }

    println!("result is {}", result);

    Ok(())
}

fn main() -> anyhow::Result<()> {
    first("input.txt")?;
    second("input.txt")?;

    Ok(())
}
