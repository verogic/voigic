//! Arabic numbers to kana, as misaki's `num2kana.Convert` (from Greatdane's
//! Convert-Numbers-to-Japanese) reads them. Its quirks are kept on purpose, so that voigic
//! matches what Kokoro was trained with: for example 1000 inside a larger number is いっせん.

const DIGITS: [&str; 10] = [
    "ゼロ",
    "いち",
    "に",
    "さん",
    "よん",
    "ご",
    "ろく",
    "なな",
    "はち",
    "きゅう",
];
const TEN: &str = "じゅう";
const HUNDRED: &str = "ひゃく";
const THOUSAND: &str = "せん";
const TEN_THOUSAND: &str = "まん";
const HUNDRED_MILLION: &str = "おく";

fn digit(number: &str, index: usize) -> &'static str {
    DIGITS[usize::from(number.as_bytes()[index] - b'0')]
}

fn two(number: &str) -> String {
    let (first, second) = (&number[..1], &number[1..2]);
    if first == "0" {
        digit(number, 1).to_string()
    } else if number == "10" {
        TEN.to_string()
    } else if first == "1" {
        format!("{TEN}{}", digit(number, 1))
    } else if second == "0" {
        format!("{}{TEN}", digit(number, 0))
    } else {
        format!("{}{TEN}{}", digit(number, 0), digit(number, 1))
    }
}

fn three(number: &str) -> String {
    let mut words = match &number[..1] {
        "1" => HUNDRED.to_string(),
        "3" => "さんびゃく".to_string(),
        "6" => "ろっぴゃく".to_string(),
        "8" => "はっぴゃく".to_string(),
        _ => format!("{}{HUNDRED}", digit(number, 0)),
    };
    if &number[1..] != "00" {
        if &number[1..2] == "0" {
            words += digit(number, 2);
        } else {
            words += &two(&number[1..]);
        }
    }
    words
}

fn four(number: &str, alone: bool) -> String {
    if number == "0000" {
        return String::new();
    }
    let number = number.trim_start_matches('0');
    match number.len() {
        1 => return digit(number, 0).to_string(),
        2 => return two(number),
        3 => return three(number),
        _ => {}
    }
    let mut words = match &number[..1] {
        "1" if alone => THOUSAND.to_string(),
        "1" => "いっせん".to_string(),
        "3" => "さんぜん".to_string(),
        "8" => "はっせん".to_string(),
        _ => format!("{}{THOUSAND}", digit(number, 0)),
    };
    if &number[1..] != "000" {
        if &number[1..2] == "0" {
            words += &two(&number[2..]);
        } else {
            words += &three(&number[1..]);
        }
    }
    words
}

fn large(number: &str) -> String {
    let split = number.len() - 4;
    let head = &number[..split];
    let mut words = match head.len() {
        1 => format!("{}{TEN_THOUSAND}", digit(head, 0)),
        2 => two(head) + TEN_THOUSAND,
        3 => three(head) + TEN_THOUSAND,
        4 => four(head, false) + TEN_THOUSAND,
        _ => {
            let mut words = format!("{}{HUNDRED_MILLION}", digit(number, 0));
            words += &four(&number[1..5], false);
            if &number[1..5] != "0000" {
                words += TEN_THOUSAND;
            }
            words
        }
    };
    words += &four(&number[split..], false);
    words
}

/// The kana reading of a whole number.
///
/// # Parameters
///
/// - `number`: ASCII digits only.
///
/// # Returns
///
/// The reading in kana. misaki stops at nine digits; voigic reads a longer number digit by
/// digit.
pub(super) fn number_kana(number: &str) -> String {
    let trimmed = number.trim_start_matches('0');
    let number = if trimmed.is_empty() { "0" } else { trimmed };
    match number.len() {
        1 => digit(number, 0).to_string(),
        2 => two(number),
        3 => three(number),
        4 => four(number, true),
        5..=9 => large(number),
        _ => (0..number.len())
            .map(|index| digit(number, index))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_numbers_as_misaki_does() {
        assert_eq!(number_kana("3"), "さん");
        assert_eq!(number_kana("15"), "じゅうご");
        assert_eq!(number_kana("105"), "ひゃくご");
        assert_eq!(number_kana("300"), "さんびゃく");
        assert_eq!(number_kana("2024"), "にせんにじゅうよん");
        assert_eq!(number_kana("1000"), "せん");
        assert_eq!(number_kana("10000"), "いちまん");
        assert_eq!(number_kana("11000"), "いちまんいっせん");
        assert_eq!(
            number_kana("123456789"),
            "いちおくにせんさんびゃくよんじゅうごまんろくせんななひゃくはちじゅうきゅう"
        );
        assert_eq!(number_kana("0"), "ゼロ");
    }
}
