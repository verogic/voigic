/// misaki's `HEPBURN` table (misaki 0.7.4, `misaki/ja.py`, Apache-2.0): kana, kana pairs and
/// Japanese punctuation, to Kokoro phonemes. Sorted by key, for a binary search.
pub(super) const KANA_PHONEMES: &[(&str, &str)] = &[
    ("«", "“"),
    ("»", "”"),
    ("—", "—"),
    ("、", ","),
    ("。", "."),
    ("《", "("),
    ("》", ")"),
    ("「", "“"),
    ("」", "”"),
    ("『", "“"),
    ("』", "”"),
    ("【", "["),
    ("】", "]"),
    ("〜", "—"),
    ("ぁ", "a"),
    ("あ", "a"),
    ("ぃ", "i"),
    ("い", "i"),
    ("いぇ", "je"),
    ("ぅ", "ɯ"),
    ("う", "ɯ"),
    ("うぃ", "βi"),
    ("うぇ", "βe"),
    ("うぉ", "βo"),
    ("ぇ", "e"),
    ("え", "e"),
    ("ぉ", "o"),
    ("お", "o"),
    ("か", "ka"),
    ("が", "ɡa"),
    ("き", "kʲi"),
    ("きぇ", "kʲe"),
    ("きゃ", "kʲa"),
    ("きゅ", "kʲɨ"),
    ("きょ", "kʲo"),
    ("ぎ", "ɡʲi"),
    ("ぎゃ", "ɡʲa"),
    ("ぎゅ", "ɡʲɨ"),
    ("ぎょ", "ɡʲo"),
    ("く", "kɯ"),
    ("くぁ", "kᵝa"),
    ("くぃ", "kᵝi"),
    ("くぇ", "kᵝe"),
    ("くぉ", "kᵝo"),
    ("ぐ", "ɡɯ"),
    ("ぐぁ", "ɡᵝa"),
    ("ぐぃ", "ɡᵝi"),
    ("ぐぇ", "ɡᵝe"),
    ("ぐぉ", "ɡᵝo"),
    ("け", "ke"),
    ("げ", "ɡe"),
    ("こ", "ko"),
    ("ご", "ɡo"),
    ("さ", "sa"),
    ("ざ", "ʣa"),
    ("し", "ɕi"),
    ("しぇ", "ɕe"),
    ("しゃ", "ɕa"),
    ("しゅ", "ɕɨ"),
    ("しょ", "ɕo"),
    ("じ", "ʥi"),
    ("じぇ", "ʥe"),
    ("じゃ", "ʥa"),
    ("じゅ", "ʥɨ"),
    ("じょ", "ʥo"),
    ("す", "sɨ"),
    ("ず", "zɨ"),
    ("せ", "se"),
    ("ぜ", "ʣe"),
    ("そ", "so"),
    ("ぞ", "ʣo"),
    ("た", "ta"),
    ("だ", "da"),
    ("ち", "ʨi"),
    ("ちぇ", "ʨe"),
    ("ちゃ", "ʨa"),
    ("ちゅ", "ʨɨ"),
    ("ちょ", "ʨo"),
    ("ぢ", "ʥi"),
    ("ぢゃ", "ʥa"),
    ("ぢゅ", "ʥɨ"),
    ("ぢょ", "ʥo"),
    ("つ", "ʦɨ"),
    ("つぁ", "ʦa"),
    ("つぃ", "ʦʲi"),
    ("つぇ", "ʦe"),
    ("つぉ", "ʦo"),
    ("づ", "zɨ"),
    ("て", "te"),
    ("てぃ", "tʲi"),
    ("てゅ", "tʲɨ"),
    ("で", "de"),
    ("でぃ", "dʲi"),
    ("でゅ", "dʲɨ"),
    ("と", "to"),
    ("とぅ", "tɯ"),
    ("ど", "do"),
    ("どぅ", "dɯ"),
    ("な", "na"),
    ("に", "ɲi"),
    ("にぇ", "ɲe"),
    ("にゃ", "ɲa"),
    ("にゅ", "ɲɨ"),
    ("にょ", "ɲo"),
    ("ぬ", "nɯ"),
    ("ね", "ne"),
    ("の", "no"),
    ("は", "ha"),
    ("ば", "ba"),
    ("ぱ", "pa"),
    ("ひ", "çi"),
    ("ひぇ", "çe"),
    ("ひゃ", "ça"),
    ("ひゅ", "çɨ"),
    ("ひょ", "ço"),
    ("び", "bʲi"),
    ("びゃ", "bʲa"),
    ("びゅ", "bʲɨ"),
    ("びょ", "bʲo"),
    ("ぴ", "pʲi"),
    ("ぴゃ", "pʲa"),
    ("ぴゅ", "pʲɨ"),
    ("ぴょ", "pʲo"),
    ("ふ", "ɸɯ"),
    ("ふぁ", "ɸa"),
    ("ふぃ", "ɸʲi"),
    ("ふぇ", "ɸe"),
    ("ふぉ", "ɸo"),
    ("ふゅ", "ɸʲɨ"),
    ("ふょ", "ɸʲo"),
    ("ぶ", "bɯ"),
    ("ぷ", "pɯ"),
    ("へ", "he"),
    ("べ", "be"),
    ("ぺ", "pe"),
    ("ほ", "ho"),
    ("ぼ", "bo"),
    ("ぽ", "po"),
    ("ま", "ma"),
    ("み", "mʲi"),
    ("みゃ", "mʲa"),
    ("みゅ", "mʲɨ"),
    ("みょ", "mʲo"),
    ("む", "mɯ"),
    ("め", "me"),
    ("も", "mo"),
    ("ゃ", "ja"),
    ("や", "ja"),
    ("ゅ", "jɯ"),
    ("ゆ", "jɯ"),
    ("ょ", "jo"),
    ("よ", "jo"),
    ("ら", "ɾa"),
    ("り", "ɾʲi"),
    ("りゃ", "ɾʲa"),
    ("りゅ", "ɾʲɨ"),
    ("りょ", "ɾʲo"),
    ("る", "ɾɯ"),
    ("れ", "ɾe"),
    ("ろ", "ɾo"),
    ("ゎ", "βa"),
    ("わ", "βa"),
    ("ゐ", "i"),
    ("ゑ", "e"),
    ("を", "o"),
    ("ゔ", "vɯ"),
    ("ゔぁ", "va"),
    ("ゔぃ", "vʲi"),
    ("ゔぇ", "ve"),
    ("ゔぉ", "vo"),
    ("ゔゅ", "bʲɨ"),
    ("ゔょ", "bʲo"),
    ("ゕ", "ka"),
    ("ゖ", "ke"),
    ("゙", ""),
    ("゚", ""),
    ("ヷ", "va"),
    ("ヸ", "vʲi"),
    ("ヹ", "ve"),
    ("ヺ", "vo"),
    ("・", " "),
    ("！", "!"),
    ("（", "("),
    ("）", ")"),
    ("，", ","),
    ("：", ":"),
    ("；", ";"),
    ("？", "?"),
    ("～", "—"),
];

/// misaki's `SUTEGANA`: the small kana that join the kana before them.
const SMALL_KANA: &str = "ゃゅょぁぃぅぇぉ";
/// misaki's `ODORI`: the repeat marks.
const REPEAT_MARKS: &str = "〃々ゝゞヽ";

/// The phonemes of one entry of misaki's table.
///
/// # Parameters
///
/// - `key`: a kana, a pair of kana or a punctuation mark.
///
/// # Returns
///
/// The phonemes, or `None`.
pub(super) fn table(key: &str) -> Option<&'static str> {
    KANA_PHONEMES
        .binary_search_by(|(entry, _)| (*entry).cmp(key))
        .ok()
        .map(|index| KANA_PHONEMES[index].1)
}

fn pair(first: char, second: char) -> Option<&'static str> {
    table(&format!("{first}{second}"))
}

fn one(kana: char) -> Option<&'static str> {
    table(kana.encode_utf8(&mut [0; 4]))
}

/// The voiced kana of an unvoiced one, as misaki's `add_dakuten`.
fn voiced(kana: char) -> Option<char> {
    let index = "かきくけこさしすせそたちつてとはひふへほ"
        .chars()
        .position(|c| c == kana)?;
    "がぎぐげござじずぜぞだぢづでどばびぶべぼ"
        .chars()
        .nth(index)
}

/// The phonemes of one hiragana with its neighbours in the same word, as misaki's
/// `_get_single_mapping`.
///
/// # Parameters
///
/// - `before`: the kana before, if any.
/// - `kana`: the kana.
/// - `after`: the kana after, if any.
///
/// # Returns
///
/// The phonemes; empty when the kana is part of the next pair or unknown.
pub(super) fn kana_phonemes(before: Option<char>, kana: char, after: Option<char>) -> String {
    if REPEAT_MARKS.contains(kana) {
        // misaki repeats the kana itself, not its phonemes, and leaves the other marks out.
        return match (kana, before) {
            ('ゝ' | 'ヽ', Some(before)) => before.to_string(),
            ('ゞ' | 'ヾ', Some(before)) => {
                voiced(before).and_then(one).unwrap_or_default().to_string()
            }
            _ => String::new(),
        };
    }
    if let Some(phonemes) = before.and_then(|before| pair(before, kana)) {
        return phonemes.to_string();
    }
    if after.is_some_and(|after| pair(kana, after).is_some()) {
        return String::new();
    }
    if let Some(after) = after.filter(|after| SMALL_KANA.contains(*after)) {
        if kana == 'っ' {
            return String::new();
        }
        let mut own: Vec<char> = one(kana).unwrap_or_default().chars().collect();
        own.pop();
        return own.into_iter().collect::<String>() + one(after).unwrap_or_default();
    }
    if SMALL_KANA.contains(kana) {
        return String::new();
    }
    match kana {
        'ー' => "ː".to_string(),
        'っ' => "ʔ".to_string(),
        'ん' => moraic_nasal(after).to_string(),
        _ => one(kana).unwrap_or_default().to_string(),
    }
}

/// The sound of ん before the next kana: m before m, p, b; ŋ before k, g; ɲ before ɲ, ʨ, ʥ;
/// n before n, t, d, ɾ, z; ɴ otherwise.
fn moraic_nasal(after: Option<char>) -> &'static str {
    let Some(next) = after.and_then(one) else {
        return "ɴ";
    };
    let first = next.chars().next().unwrap_or(' ');
    if "mpb".contains(first) {
        "m"
    } else if "kɡ".contains(first) {
        "ŋ"
    } else if ["ɲ", "ʨ", "ʥ"].iter().any(|start| next.starts_with(start)) {
        "ɲ"
    } else if "ntdɾz".contains(first) {
        "n"
    } else {
        "ɴ"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_kana_with_their_neighbours() {
        assert_eq!(kana_phonemes(None, 'か', None), "ka");
        assert_eq!(kana_phonemes(None, 'き', Some('ゃ')), "");
        assert_eq!(kana_phonemes(Some('き'), 'ゃ', None), "kʲa");
        assert_eq!(kana_phonemes(Some('か'), 'ん', Some('ぱ')), "m");
        assert_eq!(kana_phonemes(Some('ほ'), 'ん', None), "ɴ");
        assert_eq!(kana_phonemes(None, 'っ', Some('て')), "ʔ");
        assert_eq!(kana_phonemes(Some('こ'), 'ー', None), "ː");
        assert_eq!(table("。"), Some("."));
    }
}
