//! Everything that the window can say has a German translation.

use std::collections::BTreeSet;
use std::path::Path;

use gmmk_proto::{Action, Firmware, Layout};
use unglorious_app::catalog::{self, ActionGroup, KeyGroup, Letters};

fn file(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    std::fs::read_to_string(path).unwrap()
}

fn plain(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// The sources of a file from Qt Linguist, and those without a translation.
fn sources(name: &str) -> (BTreeSet<String>, Vec<String>) {
    let text = file(name);
    let (mut all, mut empty) = (BTreeSet::new(), Vec::new());
    for message in text.split("<message").skip(1) {
        let source = message.split("<source>").nth(1).unwrap();
        let source = plain(source.split("</source>").next().unwrap());
        let unfinished = message.contains("unfinished")
            || message.contains("<translation></translation>")
            || message.contains("<numerusform></numerusform>");
        if unfinished {
            empty.push(source.clone());
        }
        all.insert(source);
    }
    (all, empty)
}

/// All texts in `qsTr("...")` of the QML files.
fn spoken() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|kind| kind != "qml") {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        for part in text.split("qsTr(\"").skip(1) {
            let mut end = part.find('"').unwrap();
            while part[..end].ends_with('\\') {
                end += 1 + part[end + 1..].find('"').unwrap();
            }
            found.insert(part[..end].replace("\\\"", "\"").replace("\\n", "\n"));
        }
    }
    found
}

#[test]
fn the_window_speaks_german() {
    let (known, empty) = sources("i18n/qml_de.ts");
    assert_eq!(empty, Vec::<String>::new());
    let missing: Vec<_> = spoken().difference(&known).cloned().collect();
    assert_eq!(missing, Vec::<String>::new(), "run lupdate");
    assert!(known.len() > 200);
}

#[test]
fn names_from_the_core_are_german() {
    let mut names = BTreeSet::from(["Macros", "Side lights"].map(str::to_owned));
    names.extend(KeyGroup::ALL.iter().map(|group| group.name().to_owned()));
    for device in [None, Some(0x0007), Some(0x9999)] {
        let effects = catalog::effects(Firmware::new(0x5046, device));
        names.extend(effects.into_iter().map(|entry| entry.name.to_owned()));
    }
    for entry in catalog::actions(Letters::Qwerty) {
        names.insert(entry.group.name().to_owned());
        if entry.group == ActionGroup::Shortcuts {
            names.insert(entry.name.clone());
        }
        names.insert(catalog::action_name(entry.action, Letters::Qwerty));
    }
    names.insert(catalog::action_name(Action::Launch, Letters::Qwerty));
    for usage in 0..=u8::MAX {
        for action in [Action::Key(usage), Action::Modifier(usage)] {
            names.insert(catalog::action_name(action, Letters::Qwerty));
        }
    }
    for layout in [Layout::Ansi, Layout::Iso] {
        let actions = layout.keys().iter().filter_map(|key| key.factory_action());
        names.extend(actions.map(|action| catalog::action_name(action, Letters::Qwerty)));
    }
    let (known, empty) = sources("i18n/catalog_de.ts");
    assert_eq!(empty, Vec::<String>::new());
    // The window shows the legend of the chosen layout for signs and F keys, and
    // it puts together the names of combinations and unknown codes itself.
    let is_word = |name: &String| {
        let f_key = name
            .strip_prefix('F')
            .is_some_and(|n| n.parse::<u8>().is_ok());
        name.chars().count() > 1 && !f_key && !name.contains('+') && !name.starts_with("Key code")
    };
    let words = names.into_iter().filter(is_word);
    let missing: Vec<_> = words.filter(|name| !known.contains(name)).collect();
    assert_eq!(missing, Vec::<String>::new());
}

/// Names come from files of other people. As HTML they could load pictures from
/// the internet.
#[test]
fn no_text_is_read_as_html() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
    let mut found = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            let is_text = line.ends_with("Text {") && !line.ends_with("CapText {");
            let is_other = line.contains("Text { ") && !line.contains("CapText { ");
            assert!(!is_other, "{path:?}: keep this over several lines: {line}");
            if is_text {
                let start = lines[at..].iter().take(4);
                let plain = start.filter(|line| line.trim() == "textFormat: Text.PlainText");
                assert_eq!(plain.count(), 1, "{path:?}, line {}", at + 1);
                found += 1;
            }
        }
    }
    assert!(found >= 6);
}
