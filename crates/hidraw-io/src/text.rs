//! Makes text from devices and the system safe to show and to pass on.

const REMOVED: &str = "[removed]";
/// Shorter serial numbers identify nobody, but are often part of normal words.
const MIN_SERIAL: usize = 4;

/// One line of plain text with at most `max` characters. Everything that could
/// control a terminal or hide text is dropped.
pub fn clean(text: &str, max: usize) -> String {
    let plain: String = text
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c.is_ascii_graphic() {
                c
            } else {
                ' '
            }
        })
        .collect();
    let words: Vec<&str> = plain.split_whitespace().collect();
    words.join(" ").chars().take(max).collect()
}

/// Like [`clean`], but without `serials` and without words that look like one.
pub(crate) fn clean_name(text: &str, serials: &[String], max: usize) -> String {
    // Shorten last: half a serial number would not be recognised any more.
    let mut name = clean(text, usize::MAX);
    for serial in serials {
        name = remove(&name, serial);
    }
    let words: Vec<&str> = name
        .split(' ')
        .map(|word| {
            if looks_like_serial(word) || serials.iter().any(|s| is_part(word, s)) {
                REMOVED
            } else {
                word
            }
        })
        .collect();
    clean(&words.join(" "), max)
}

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Letters and digits only, so that `AB-12 34` is found as `ab1234`.
fn folded(text: &str) -> String {
    let letters = text.chars().filter(|c| c.is_alphanumeric());
    letters.map(fold).collect()
}

/// Names often end with the last digits of the serial number. Words without a
/// digit stay, because some serial numbers contain the name of the model.
fn is_part(word: &str, serial: &str) -> bool {
    let word = folded(word);
    word.chars().count() >= MIN_SERIAL
        && word.contains(char::is_numeric)
        && folded(serial).contains(&word)
}

fn remove(text: &str, serial: &str) -> String {
    let needle: Vec<char> = folded(serial).chars().collect();
    if needle.len() < MIN_SERIAL {
        return text.to_owned();
    }
    let letters: Vec<(usize, char)> = text
        .char_indices()
        .filter(|(_, c)| c.is_alphanumeric())
        .collect();
    let mut out = String::new();
    let (mut copied, mut at) = (0, 0);
    while let Some(window) = letters.get(at..at + needle.len()) {
        if window
            .iter()
            .map(|(_, c)| fold(*c))
            .eq(needle.iter().copied())
        {
            let (last, c) = window[window.len() - 1];
            out.push_str(&text[copied..window[0].0]);
            out.push_str(REMOVED);
            copied = last + c.len_utf8();
            at += needle.len();
        } else {
            at += 1;
        }
    }
    out + &text[copied..]
}

/// Some devices carry a serial number or radio address in their name only.
fn looks_like_serial(word: &str) -> bool {
    let letters: Vec<char> = word.chars().filter(|c| c.is_alphanumeric()).collect();
    let digits = letters.iter().filter(|c| c.is_numeric()).count();
    let hex = letters.iter().all(char::is_ascii_hexdigit);
    letters.len() >= 8 && digits >= 5 || letters.len() >= 12 && digits > 0 && hex
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_characters_and_length() {
        assert_eq!(clean("a\x1b[31m\nb\u{202e}c\0", 80), "a [31m b c");
        assert_eq!(clean(&"x".repeat(500), 80).len(), 80);
        assert_eq!(clean("Tastatur für Ä", 80), "Tastatur für Ä");
    }

    #[test]
    fn serial_numbers_leave_the_name() {
        let name = |text: &str, serial: &str| clean_name(text, &[serial.into()], 40);
        assert_eq!(name("Pad AB-12 cd", "ab12CD"), "Pad [removed]");
        assert_eq!(
            name("Pad wxyzwxyz end", "WXYZ"),
            "Pad [removed][removed] end"
        );
        assert_eq!(name("Pad 0012345678", ""), "Pad [removed]");
        assert_eq!(name("Pad AA:BB:CC:DD:EE:01", ""), "Pad [removed]");
        assert_eq!(name("removed", "removed"), REMOVED);
        assert_eq!(name("Pad (4F2a)", "0011-4f2A"), "Pad [removed]");
        assert_eq!(name("Pad 75% K70", "PAD-K70-0001"), "Pad 75% K70");
        // The end of the serial number lies behind the limit.
        let long = format!("{} secret-serial", "x".repeat(33));
        assert!(!name(&long, "secret-serial").contains("secret"));
    }

    #[test]
    fn normal_names_stay() {
        for name in ["GMMK 3 PRO 75% (HE)", "MODEL O 2 PRO 4k/8kHz Edition", "K1"] {
            assert_eq!(clean_name(name, &["1".into()], 80), name);
        }
    }
}
