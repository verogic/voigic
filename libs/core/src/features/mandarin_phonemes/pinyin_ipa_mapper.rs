/// The IPA of each pinyin initial: the first variant of misaki's `INITIAL_MAPPING`.
const INITIALS: [(&str, &str); 21] = [
    ("zh", "\u{AB67}"),
    ("ch", "\u{AB67}ʰ"),
    ("sh", "ʂ"),
    ("b", "p"),
    ("c", "ʦʰ"),
    ("d", "t"),
    ("f", "f"),
    ("g", "k"),
    ("h", "x"),
    ("j", "ʨ"),
    ("k", "kʰ"),
    ("l", "l"),
    ("m", "m"),
    ("n", "n"),
    ("p", "pʰ"),
    ("q", "ʨʰ"),
    ("r", "ɻ"),
    ("s", "s"),
    ("t", "tʰ"),
    ("x", "ɕ"),
    ("z", "ʦ"),
];

/// The IPA of each final; `0` marks where the tone goes.
const FINALS: [(&str, &str); 35] = [
    ("a", "a0"),
    ("ai", "ai̯0"),
    ("an", "a0n"),
    ("ang", "a0ŋ"),
    ("ao", "au̯0"),
    ("e", "ɤ0"),
    ("ei", "ei̯0"),
    ("en", "ə0n"),
    ("eng", "ə0ŋ"),
    ("i", "i0"),
    ("ia", "ja0"),
    ("ian", "jɛ0n"),
    ("iang", "ja0ŋ"),
    ("iao", "jau̯0"),
    ("ie", "je0"),
    ("in", "i0n"),
    ("iou", "jou̯0"),
    ("ing", "i0ŋ"),
    ("iong", "jʊ0ŋ"),
    ("ong", "ʊ0ŋ"),
    ("ou", "ou̯0"),
    ("u", "u0"),
    ("uei", "wei̯0"),
    ("ua", "wa0"),
    ("uai", "wai̯0"),
    ("uan", "wa0n"),
    ("uen", "wə0n"),
    ("uang", "wa0ŋ"),
    ("ueng", "wə0ŋ"),
    ("uo", "wo0"),
    ("o", "wo0"),
    ("ü", "y0"),
    ("üe", "ɥe0"),
    ("üan", "ɥɛ0n"),
    ("ün", "y0n"),
];

/// Whole syllables that misaki maps on their own: syllabic consonants and interjections.
const WHOLE: [(&str, &str); 9] = [
    ("hm", "hm0"),
    ("hng", "hŋ0"),
    ("m", "m0"),
    ("n", "n0"),
    ("ng", "ŋ0"),
    ("io", "jɔ0"),
    ("ê", "ɛ0"),
    ("er", "ɚ0"),
    ("o", "ɔ0"),
];

/// The tone arrows of misaki's `retone`, by tone number. Tone 5 (neutral) has none.
const TONES: [&str; 6] = ["", "→", "↗", "↓", "↘", ""];

/// Turns one pinyin syllable with its tone number at the end (`zhong1`, `de5`) into Kokoro
/// phonemes, as misaki's `py2ipa` does.
///
/// # Parameters
///
/// - `syllable`: the syllable, with `ü` or `v`, and a tone number from 1 to 5 (none means 5).
///
/// # Returns
///
/// The phonemes, or `None` when the syllable is not pinyin.
pub(super) fn pinyin_ipa(syllable: &str) -> Option<String> {
    let syllable = syllable.replace('v', "ü");
    let (plain, tone) = match syllable.chars().last()?.to_digit(10) {
        Some(tone @ 1..=5) => (&syllable[..syllable.len() - 1], tone as usize),
        Some(_) => return None,
        None => (syllable.as_str(), 5),
    };
    let ipa = if let Some((_, ipa)) = WHOLE.iter().find(|(py, _)| *py == plain) {
        (*ipa).to_string()
    } else {
        let (initial, rest) = split_initial(plain);
        let final_ = strict_final(initial, rest)?;
        let initial_ipa = INITIALS
            .iter()
            .find(|(py, _)| *py == initial)
            .map_or("", |(_, ipa)| ipa);
        let final_ipa = match (initial, final_.as_str()) {
            ("zh" | "ch" | "sh" | "r" | "z" | "c" | "s", "i") => "ɨ0",
            _ => FINALS.iter().find(|(py, _)| *py == final_)?.1,
        };
        format!("{initial_ipa}{final_ipa}")
    };
    // misaki removes the non-syllabic mark (U+032F) from the whole result.
    Some(ipa.replace('0', TONES[tone]).replace('\u{32F}', ""))
}

/// Splits the initial from the rest, as written. `y` and `w` are not initials in strict pinyin.
fn split_initial(plain: &str) -> (&str, &str) {
    for (initial, _) in INITIALS {
        if let Some(rest) = plain.strip_prefix(initial) {
            if !rest.is_empty() {
                return (initial, rest);
            }
        }
    }
    ("", plain)
}

/// The strict final, as pypinyin's `to_finals(strict=True, v_to_u=True)` gives it.
fn strict_final(initial: &str, rest: &str) -> Option<String> {
    let jqx = matches!(initial, "j" | "q" | "x");
    let final_ = if initial.is_empty() {
        if let Some(after_y) = rest.strip_prefix('y') {
            match after_y {
                "i" | "in" | "ing" => after_y.to_string(),
                "u" | "ü" => "ü".into(),
                "ue" | "üe" => "üe".into(),
                "uan" | "üan" => "üan".into(),
                "un" | "ün" => "ün".into(),
                "ou" => "iou".into(),
                "ong" => "iong".into(),
                _ => format!("i{after_y}"),
            }
        } else if let Some(after_w) = rest.strip_prefix('w') {
            match after_w {
                "u" => "u".into(),
                "ei" => "uei".into(),
                "en" => "uen".into(),
                "eng" => "ueng".into(),
                _ => format!("u{after_w}"),
            }
        } else {
            rest.to_string()
        }
    } else if jqx && rest.starts_with('u') {
        format!("ü{}", &rest[1..])
    } else {
        match rest {
            "iu" => "iou".into(),
            "ui" => "uei".into(),
            "un" => "uen".into(),
            _ => rest.to_string(),
        }
    };
    Some(final_)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_syllables_as_misaki_does() {
        for (pinyin, ipa) in [
            ("zhong1", "\u{AB67}ʊ→ŋ"),
            ("guo2", "kwo↗"),
            ("ni3", "ni↓"),
            ("hao3", "xau↓"),
            ("de5", "tɤ"),
            ("shi4", "ʂɨ↘"),
            ("si4", "sɨ↘"),
            ("xue2", "ɕɥe↗"),
            ("yu3", "y↓"),
            ("you3", "jou↓"),
            ("wei4", "wei↘"),
            ("lv4", "ly↘"),
            ("jiu3", "ʨjou↓"),
            ("dui4", "twei↘"),
            ("lun4", "lwə↘n"),
            ("er2", "ɚ↗"),
            ("yi1", "i→"),
            ("wu3", "u↓"),
            ("ri4", "ɻɨ↘"),
            ("qu4", "ʨʰy↘"),
        ] {
            assert_eq!(pinyin_ipa(pinyin).as_deref(), Some(ipa), "{pinyin}");
        }
    }
}
