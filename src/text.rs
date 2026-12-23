/// ASCII digits, without the invisible direction marks that a number copied out of Arabic text brings
/// along.
pub(crate) fn plain(text: &str) -> impl Iterator<Item = char> {
    text.chars().filter_map(|c| match c {
        '\u{200e}' | '\u{200f}' | '\u{61c}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {
            None
        }
        _ => Some(ascii_digit(c).unwrap_or(c)),
    })
}

/// Plain text without its spaces and separators: the form in which most numbers are checked.
pub(crate) fn compact(text: &str) -> String {
    plain(text)
        .filter(|&c| !is_space(c) && !matches!(c, '.' | '/' | '-'))
        .collect()
}

/// The digits alone.
pub(crate) fn digits(text: &str) -> String {
    text.chars().filter_map(ascii_digit).collect()
}

/// A number of at most `width` digits, with its leading zeros.
pub(crate) fn padded(text: &str, width: usize) -> Option<String> {
    let number = compact(text);
    let fits = (1..=width).contains(&number.len()) && is_digits(&number);
    fits.then(|| format!("{number:0>width$}"))
}

pub(crate) fn is_digits(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit())
}

/// The spaces of JavaScript, which are not those of `char::is_whitespace`.
pub(crate) const fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t'..='\r'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

fn ascii_digit(c: char) -> Option<char> {
    let zero = match c {
        '0'..='9' => return Some(c),
        '٠'..='٩' => '٠',
        '۰'..='۹' => '۰',
        _ => return None,
    };
    char::from_digit(u32::from(c) - u32::from(zero), 10)
}
