use std::str::from_utf8;

pub fn series(digits: &str, len: usize) -> Vec<String> {
    digits
        .as_bytes()
        .windows(len)
        .into_iter()
        .map(|w| from_utf8(w).unwrap().to_string())
        .collect()
}
