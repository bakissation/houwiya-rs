/// The remainder of any number of ASCII digits by 97.
pub(crate) fn mod97(digits: &str) -> u32 {
    digits
        .bytes()
        .fold(0, |rest, digit| (rest * 10 + u32::from(digit - b'0')) % 97)
}
