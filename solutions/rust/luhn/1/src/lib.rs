use std::ops::Not;

/// Check a Luhn checksum.
pub fn is_valid(code: &str) -> bool {
    let code = code.trim().replace(" ", "");
    if code.chars().all(|w| w.is_numeric()).not() {
        return false;
    }
    if code.len() == 1 {
        return false;
    }
    let res = code
        .chars()
        .rev()
        .enumerate()
        .map(|(i, val)| {
            let mut ival = val.to_digit(10).expect("Validate above") as u64;
            if i.is_multiple_of(2).not() {
                ival *= 2;
                if ival > 9 {
                    ival -= 9
                }
            }
            ival
        })
        .sum::<u64>();
    dbg!(res);
    res.is_multiple_of(10)
}
