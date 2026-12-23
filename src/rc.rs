use crate::text;
use crate::{IdError, Parsed, Wilaya, lookup_wilaya};

/// Who is registered, by the letter of an RC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum EntityType {
    /// A person, `A` or `أ`.
    Physique,
    /// A company, `B` or `ب`.
    Morale,
}

/// The parts of an RC, as far as they were found: an RC that is refused may still give some.
#[derive(Clone, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Rc {
    /// From the letter.
    pub entity_type: Option<EntityType>,
    /// The year of registration, from the digits before or after the letter: 90 to 99 are 19YY.
    pub year: Option<u16>,
    /// The digits of the number itself, without the year and the wilaya.
    pub sequence: Option<String>,
    /// The wilaya, when its code is written beside the number.
    pub wilaya: Option<Wilaya>,
}

no_digits!(Rc);

/// Reads an RC, the number in the trade register.
///
/// No law gives its form, and people write it in many ways: `24B9000001`, `2024 ب 9000001`,
/// `B24/9000001`, `24B9000001 00/16`, `16/00-9000001B24`. A letter A or B on its own and a number are
/// enough.
///
/// The wilaya is read when a slash, a hyphen or a dot sets its code off. After a space alone, two
/// digits are read as part of the number.
///
/// Four digits at the end are the year only when the text gives the wilaya elsewhere: `9000001B2016`
/// may be of 2016, or of 2020 in the wilaya 16, and gets no year.
#[must_use]
pub fn parse_rc(text: &str) -> Parsed<Rc> {
    let normalized = normalize(text);
    let (rest, wilaya) = take_wilaya(&normalized);
    let compact = text::compact(&rest);

    let (entity_type, year, sequence) = match around_letter(&compact) {
        Some((year, letter, sequence)) if is_year(year) && sequence.len() >= 3 => {
            (Some(letter), Some(full_year(year)), Some(sequence))
        }
        Some((sequence, letter, year))
            if sequence.len() >= 4
                && (year.len() == 2 || wilaya.is_some() && is_full_year(year)) =>
        {
            (Some(letter), Some(full_year(year)), Some(sequence))
        }
        _ => {
            let mut runs = compact.split(|c: char| !c.is_ascii_digit());
            (lone_letter(&rest), None, runs.find(|run| run.len() >= 4))
        }
    };
    let parts = Rc {
        entity_type,
        year,
        sequence: sequence.map(str::to_owned),
        wilaya,
    };
    Parsed {
        normalized,
        error: (entity_type.is_none() || sequence.is_none()).then_some(IdError::RcFormat),
        parts: (parts != Rc::default()).then_some(parts),
    }
}

const SEPARATORS: [char; 4] = [' ', '.', '/', '-'];

fn normalize(text: &str) -> String {
    let letters: String = text::plain(text)
        .filter_map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ا' | 'ٱ' => Some('A'),
            'ب' => Some('B'),
            // The stroke that lengthens a letter, and a hamza or a madda written apart from its alif.
            '\u{640}' | '\u{653}'..='\u{655}' => None,
            _ => Some(c),
        })
        .collect();
    let letters = letters.to_uppercase();
    let words = letters
        .split(text::is_space)
        .filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join(" ")
}

/// Takes the wilaya out of the text, with its branch if there is one, so that their digits join
/// neither the sequence nor the year.
fn take_wilaya(normalized: &str) -> (String, Option<Wilaya>) {
    let mut text = normalized.to_owned();
    for spaced in [" /", "/ ", " -", "- "] {
        text = text.replace(spaced, spaced.trim());
    }
    let text = dots_to_hyphens(&text);
    let text = letter_first(&text).unwrap_or(text);
    let text = letter_last(&text).unwrap_or(text);
    let is_letter = |between: &str| matches!(text::compact(between).as_str(), "A" | "B");

    let (mut before, mut ahead) = split_while(&text, |c| !is_digit(c));
    let mut rest = before.to_owned();
    let mut wilaya = None;
    let mut is_first = true;
    while !ahead.is_empty() {
        let (group, next) = split_while(ahead, |c| is_digit(c) || matches!(c, '/' | '-'));
        let (behind, next) = split_while(next, |c| !is_digit(c));
        let is_after_letter = !is_first && is_letter(before);
        let is_before_letter = !next.is_empty() && is_letter(behind);
        match read_group(group, is_first, is_after_letter, is_before_letter) {
            Some((number, found)) => {
                rest.extend([" ", number, " "]);
                wilaya = wilaya.or(found);
            }
            None => rest.push_str(group),
        }
        rest.push_str(behind);
        (before, ahead, is_first) = (behind, next, false);
    }
    (rest, wilaya)
}

/// `9000001.16.00` as `9000001-16-00`. Dots cut a number into groups of digits, unless it stands between
/// them in one piece.
fn dots_to_hyphens(text: &str) -> String {
    text.split_inclusive(|c| !is_digit(c) && c != '.')
        .map(|part| {
            let is_whole = part.split(|c| !is_digit(c)).any(|run| run.len() >= 6);
            part.replace('.', if is_whole { "-" } else { "." })
        })
        .collect()
}

/// `B24/9000001` as `24B9000001`, at the start of the digits or behind a wilaya and its branch.
fn letter_first(text: &str) -> Option<String> {
    let digits_at = text.find(is_digit)?;
    text.match_indices(['A', 'B']).find_map(|(at, letter)| {
        let (before, behind) = (&text[..at], &text[at + 1..]);
        let is_free = if at < digits_at {
            !before.ends_with(char::is_alphabetic)
        } else {
            is_pair(before[digits_at..].trim_end_matches(SEPARATORS))
        };
        let (year, behind) = split_while(behind.trim_start_matches(SEPARATORS), is_digit);
        let number = behind.strip_prefix(['/', '-'])?;
        let is_number = number.bytes().take_while(u8::is_ascii_digit).count() >= 3;
        (is_free && is_year(year) && is_number).then(|| format!("{before} {year}{letter}{number}"))
    })
}

/// `9000001/24B` as `9000001B24`, at the end of the digits or in front of a wilaya and its branch.
fn letter_last(text: &str) -> Option<String> {
    text.match_indices(['A', 'B']).find_map(|(at, letter)| {
        let (before, behind) = (&text[..at], &text[at + 1..]);
        let (next, _) = split_while(behind.trim_start_matches(SEPARATORS), |c| {
            is_digit(c) || matches!(c, '/' | '-')
        });
        let is_free = if next.is_empty() {
            !behind.starts_with(char::is_alphabetic)
        } else {
            is_pair(next.trim_end_matches(['/', '-']))
        };
        let before = before.trim_end_matches(SEPARATORS);
        let year = before.rsplit(|c| !is_digit(c)).next()?;
        let number = before.strip_suffix(year)?.strip_suffix(['/', '-'])?;
        let digits = number.bytes().rev().take_while(u8::is_ascii_digit);
        (is_free && is_year(year) && digits.count() >= 3)
            .then(|| format!("{number}{letter}{year} {behind}"))
    })
}

/// Two codes: `16/00`.
fn is_pair(text: &str) -> bool {
    matches!(text.as_bytes(), [a, b, b'/' | b'-', c, d]
        if [a, b, c, d].iter().all(|digit| digit.is_ascii_digit()))
}

/// Digits joined by slashes or hyphens: the wilaya, alone or with its branch (`16/00`), and the number
/// or the year if one of them is there (`9000001/16`, `16-24`).
fn read_group(
    text: &str,
    is_first: bool,
    is_after_letter: bool,
    is_before_letter: bool,
) -> Option<(&str, Option<Wilaya>)> {
    let mut codes: Vec<&str> = text
        .split(['/', '-'])
        .filter(|part| !part.is_empty())
        .collect();
    if codes.len() < 2 {
        return None;
    }
    // Four digits may be the year of a date. What stands beside the letter is the number or the year,
    // never a code.
    let at = codes
        .iter()
        .position(|part| part.len() > 2 && !is_full_year(part))
        .or(is_after_letter.then_some(0))
        .or(is_before_letter.then_some(codes.len() - 1));
    let number = at.map_or("", |at| codes.remove(at));
    if codes.iter().any(|code| code.len() != 2) {
        return None;
    }
    // One more code may stand behind the branch (16/00/01). Without a long number, three codes are a date
    // or a phone number.
    if codes.len() > if number.len() > 4 { 3 } else { 2 } {
        return None;
    }
    // In front of the number the wilaya comes first (16/00), behind it last (00/16).
    if !at.map_or(is_first, |at| at > 0) && codes.len() == 2 {
        codes.reverse();
    }
    let wilaya = codes.into_iter().find_map(lookup_wilaya);
    // Hyphens cut a number too.
    (wilaya.is_some() || text.contains('/')).then_some((number, wilaya))
}

/// The first digits of the text, the letter behind them and the digits behind that.
fn around_letter(text: &str) -> Option<(&str, EntityType, &str)> {
    let (_, text) = split_while(text, |c| !is_digit(c));
    let (before, rest) = split_while(text, is_digit);
    let (letter, rest) = match rest.strip_prefix('A') {
        Some(rest) => (EntityType::Physique, rest),
        None => (EntityType::Morale, rest.strip_prefix('B')?),
    };
    Some((before, letter, split_while(rest, is_digit).0))
}

/// A letter inside a word is not the one looked for.
fn lone_letter(text: &str) -> Option<EntityType> {
    let alone = |letter: char| {
        text.match_indices(letter).any(|(at, _)| {
            !text[..at].ends_with(char::is_alphabetic)
                && !text[at + 1..].starts_with(char::is_alphabetic)
        })
    };
    if alone('B') {
        Some(EntityType::Morale)
    } else if alone('A') {
        Some(EntityType::Physique)
    } else {
        None
    }
}

fn is_year(digits: &str) -> bool {
    digits.len() == 2 || is_full_year(digits)
}

/// The register dates from 1990.
fn is_full_year(digits: &str) -> bool {
    digits.len() == 4 && ("1990"..="2099").contains(&digits)
}

/// `digits` are the last two of the year, or all four.
fn full_year(digits: &str) -> u16 {
    let year = digits
        .bytes()
        .fold(0, |year, digit| year * 10 + u16::from(digit - b'0'));
    match year {
        0..90 => 2000 + year,
        90..100 => 1900 + year,
        _ => year,
    }
}

fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn split_while(text: &str, keep: impl Fn(char) -> bool) -> (&str, &str) {
    text.split_at(text.find(|c| !keep(c)).unwrap_or(text.len()))
}
