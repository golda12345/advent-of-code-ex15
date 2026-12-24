use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum HashError {
    #[error("could not read the file")]
    Io(#[from] std::io::Error),
}

pub(crate) fn calc_hash(step: &str) -> Result<u32, HashError> {
    let mut result: u32 = 0;
    for char in step.chars() {
        result += char as u32;
        result *= 17;
        result %= 256;
    }

    Ok(result)
}

pub(crate) fn calc_sum_hashes(steps: &[String]) -> Result<u32, HashError> {
    steps
        .iter()
        .map(|step| calc_hash(step))
        .sum::<Result<u32, HashError>>()
}
