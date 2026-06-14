use rand::prelude::*;

const SHORT_CODE_LENGTH: usize = 6;

pub fn generate_short_code() -> String {
    rand::rng()
        .sample_iter(rand::distr::Alphanumeric)
        .take(SHORT_CODE_LENGTH)
        .map(char::from)
        .collect()
}