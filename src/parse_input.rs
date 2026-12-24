use std::fs::{self};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum ParseError {
    #[error("could not read the file")]
    Io(#[from] std::io::Error),
    #[error("no command in the step")]
    Command,
    #[error("couldnt parse")]
    IntError(#[from] std::num::ParseIntError),
}

pub(crate) enum Operation {
    Add,
    Remove,
}

pub(crate) struct Command {
    pub(crate) label: String,
    pub(crate) lens: u8,
    pub(crate) operation: Operation,
}

impl Command {
    fn new(label: &str, lens: u8, operation: Operation) -> Self {
        Self {
            label: label.to_string(),
            lens,
            operation,
        }
    }
}

pub(crate) fn parse_steps_no_operation(file_path: &str) -> Result<Vec<String>, ParseError> {
    let all_data: String = fs::read_to_string(file_path)?.lines().collect();
    let steps: Vec<String> = all_data.split(",").map(String::from).collect();

    Ok(steps)
}

pub(crate) fn parse_steps(file_path: &str) -> Result<Vec<Command>, ParseError> {
    let all_data: String = fs::read_to_string(file_path)?.lines().collect();
    all_data.split(",").map(parse_step).collect()
}

pub(crate) fn parse_step(step: &str) -> Result<Command, ParseError> {
    match step.split_once("=") {
        Some((label, focal_lens)) => Ok(Command::new(
            label,
            focal_lens.parse::<u8>()?,
            Operation::Add,
        )),
        None => match step.split_once("-") {
            Some((label, _)) => Ok(Command::new(label, 0, Operation::Remove)),
            None => Err(ParseError::Command),
        },
    }
}
