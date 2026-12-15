const DIGITS: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];

/// Writes the Arabic numbers in a text as Chinese words, as `cn2an.transform(text, "an2cn")`
/// does for whole numbers, decimals, percentages and years before 年.
///
/// # Parameters
///
/// - `text`: the text.
///
/// # Returns
///
/// The text with Chinese numbers.
pub(super) fn chinese_numbers(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        let whole: String = chars[start..i].iter().collect();
        let mut decimals = String::new();
        if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
            i += 1;
            while i < chars.len() && chars[i].is_ascii_digit() {
                decimals.push(chars[i]);
                i += 1;
            }
        }
        let percent = i < chars.len() && (chars[i] == '%' || chars[i] == '％');
        if percent {
            i += 1;
            out.push_str("百分之");
        }
        if chars.get(i) == Some(&'年') && decimals.is_empty() && !percent {
            out.extend(whole.chars().map(digit_word));
        } else {
            out.push_str(&integer_words(&whole));
        }
        if !decimals.is_empty() {
            out.push('点');
            out.extend(decimals.chars().map(digit_word));
        }
    }
    out
}

fn digit_word(digit: char) -> char {
    DIGITS[digit.to_digit(10).unwrap_or(0) as usize]
}

/// A whole number in Chinese words, in groups of 10 000 (万, 亿).
fn integer_words(digits: &str) -> String {
    let digits = digits.trim_start_matches('0');
    if digits.is_empty() {
        return "零".into();
    }
    if digits.len() > 16 {
        return digits.chars().map(digit_word).collect();
    }
    let groups: Vec<&str> = {
        let mut groups = Vec::new();
        let mut end = digits.len();
        while end > 0 {
            let start = end.saturating_sub(4);
            groups.push(&digits[start..end]);
            end = start;
        }
        groups
    };
    let big = ["", "万", "亿", "万亿"];
    let mut out = String::new();
    let mut zero_pending = false;
    for (index, group) in groups.iter().enumerate().rev() {
        let value: u32 = group.parse().unwrap_or(0);
        if value == 0 {
            zero_pending = !out.is_empty();
            continue;
        }
        if zero_pending || (!out.is_empty() && value < 1000) {
            out.push('零');
        }
        zero_pending = false;
        out.push_str(&group_words(value));
        out.push_str(big[index]);
    }
    // 一十 at the start is said 十.
    if out.starts_with("一十") {
        out.remove(0);
    }
    out
}

/// A number from 1 to 9999 in Chinese words.
fn group_words(value: u32) -> String {
    let units = ["千", "百", "十", ""];
    let digits = [value / 1000, value / 100 % 10, value / 10 % 10, value % 10];
    let mut out = String::new();
    let mut zero = false;
    let first = digits.iter().position(|&d| d != 0).unwrap_or(3);
    for (place, &digit) in digits.iter().enumerate().skip(first) {
        if digit == 0 {
            zero = true;
            continue;
        }
        if zero {
            out.push('零');
            zero = false;
        }
        out.push(DIGITS[digit as usize]);
        out.push_str(units[place]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_numbers_as_chinese_words() {
        for (from, to) in [
            ("我有3个", "我有三个"),
            ("10", "十"),
            ("15", "十五"),
            ("105", "一百零五"),
            ("2024年", "二零二四年"),
            ("3.14", "三点一四"),
            ("50%", "百分之五十"),
            ("10001", "一万零一"),
            ("120000", "十二万"),
        ] {
            assert_eq!(chinese_numbers(from), to, "{from}");
        }
    }
}
