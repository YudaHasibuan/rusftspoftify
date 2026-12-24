//! Offline dual-line romanization for lyrics (Korean Hangul, Japanese Kana,
//! and Russian Cyrillic). Zero network requests, zero extra dependencies.

const HANGUL_L: [&str; 19] = [
    "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p",
    "h",
];
const HANGUL_V: [&str; 21] = [
    "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we",
    "wi", "yu", "eu", "ui", "i",
];
const HANGUL_T: [&str; 28] = [
    "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p", "p",
    "t", "t", "ng", "t", "t", "k", "t", "p", "t",
];

fn hangul_syllable(ch: char) -> Option<String> {
    let code = ch as u32;
    if !(0xAC00..=0xD7A3).contains(&code) {
        return None;
    }
    let idx = (code - 0xAC00) as usize;
    let l = idx / 588;
    let v = (idx % 588) / 28;
    let t = idx % 28;
    Some(format!("{}{}{}", HANGUL_L[l], HANGUL_V[v], HANGUL_T[t]))
}

fn kana_to_romaji(ch: char) -> Option<&'static str> {
    // Map katakana U+30A1..=U+30F6 to hiragana equivalent first.
    let c = match ch as u32 {
        0x30A1..=0x30F6 => char::from_u32(ch as u32 - 0x60).unwrap_or(ch),
        _ => ch,
    };
    Some(match c {
        'あ' => "a", 'い' => "i", 'う' => "u", 'え' => "e", 'お' => "o",
        'か' => "ka", 'き' => "ki", 'く' => "ku", 'け' => "ke", 'こ' => "ko",
        'さ' => "sa", 'し' => "shi", 'す' => "su", 'せ' => "se", 'そ' => "so",
        'た' => "ta", 'ち' => "chi", 'つ' => "tsu", 'て' => "te", 'と' => "to",
        'な' => "na", 'に' => "ni", 'ぬ' => "nu", 'ね' => "ne", 'の' => "no",
        'は' => "ha", 'ひ' => "hi", 'ふ' => "fu", 'へ' => "he", 'ほ' => "ho",
        'ま' => "ma", 'み' => "mi", 'む' => "mu", 'め' => "me", 'も' => "mo",
        'や' => "ya", 'ゆ' => "yu", 'よ' => "yo",
        'ら' => "ra", 'り' => "ri", 'る' => "ru", 'れ' => "re", 'ろ' => "ro",
        'わ' => "wa", 'を' => "o", 'ん' => "n",
        'が' => "ga", 'ぎ' => "gi", 'ぐ' => "gu", 'げ' => "ge", 'ご' => "go",
        'ざ' => "za", 'じ' => "ji", 'ず' => "zu", 'ぜ' => "ze", 'ぞ' => "zo",
        'だ' => "da", 'ぢ' => "ji", 'づ' => "zu", 'で' => "de", 'ど' => "do",
        'ば' => "ba", 'び' => "bi", 'ぶ' => "bu", 'べ' => "be", 'ぼ' => "bo",
        'ぱ' => "pa", 'ぴ' => "pi", 'ぷ' => "pu", 'ぺ' => "pe", 'ぽ' => "po",
        'ゃ' => "ya", 'ゅ' => "yu", 'ょ' => "yo",
        'ぁ' => "a", 'ぃ' => "i", 'ぅ' => "u", 'ぇ' => "e", 'ぉ' => "o",
        'っ' => "", 'ー' => "-",
        _ => return None,
    })
}

fn cyrillic_to_latin(ch: char) -> Option<&'static str> {
    Some(match ch {
        'А' => "A", 'а' => "a", 'Б' => "B", 'б' => "b", 'В' => "V", 'в' => "v",
        'Г' => "G", 'г' => "g", 'Д' => "D", 'д' => "d", 'Е' => "E", 'е' => "e",
        'Ё' => "Yo", 'ё' => "yo", 'Ж' => "Zh", 'ж' => "zh", 'З' => "Z", 'з' => "z",
        'И' => "I", 'и' => "i", 'Й' => "Y", 'й' => "y", 'К' => "K", 'к' => "k",
        'Л' => "L", 'л' => "l", 'М' => "M", 'м' => "m", 'Н' => "N", 'н' => "n",
        'О' => "O", 'о' => "o", 'П' => "P", 'п' => "p", 'Р' => "R", 'р' => "r",
        'С' => "S", 'с' => "s", 'Т' => "T", 'т' => "t", 'У' => "U", 'у' => "u",
        'Ф' => "F", 'ф' => "f", 'Х' => "Kh", 'х' => "kh", 'Ц' => "Ts", 'ц' => "ts",
        'Ч' => "Ch", 'ч' => "ch", 'Ш' => "Sh", 'ш' => "sh", 'Щ' => "Shch", 'щ' => "shch",
        'Ъ' | 'ъ' => "", 'Ы' => "Y", 'ы' => "y", 'Ь' | 'ь' => "",
        'Э' => "E", 'э' => "e", 'Ю' => "Yu", 'ю' => "yu", 'Я' => "Ya", 'я' => "ya",
        _ => return None,
    })
}

/// Returns `Some(romanized)` when `text` contains Hangul, Kana, or Cyrillic
/// characters. Returns `None` for already-Latin lines so UI stays clean.
pub fn romanize_line(text: &str) -> Option<String> {
    let mut converted = false;
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if let Some(s) = hangul_syllable(ch) {
            out.push_str(&s);
            converted = true;
        } else if let Some(s) = kana_to_romaji(ch) {
            out.push_str(s);
            converted = true;
        } else if let Some(s) = cyrillic_to_latin(ch) {
            out.push_str(s);
            converted = true;
        } else {
            out.push(ch);
        }
    }
    converted.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn romanizes_hangul_kana_cyrillic_and_skips_latin() {
        assert_eq!(romanize_line("Hello world"), None);
        assert_eq!(romanize_line("안녕"), Some("annyeong".into()));
        assert_eq!(romanize_line("ありがとう"), Some("arigatou".into()));
        assert_eq!(romanize_line("Привет"), Some("Privet".into()));
    }
}
