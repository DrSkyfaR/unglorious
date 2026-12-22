//! How the user gets access to the keyboard.

use std::path::Path;

use unglorious_core::UDEV_RULE;

const RULE: &str = include_str!("../../../packaging/udev/70-unglorious.rules");
const RELOAD: &str = "sudo udevadm control --reload\n\
                      sudo udevadm trigger --subsystem-match=hidraw --action=add";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessHelp {
    /// The rule is there, so it only has to be used.
    pub rule_installed: bool,
    /// For any shell. Contains the whole rule, so nothing hidden is run as root.
    pub command: String,
}

/// `root` is `/` except in tests and in the demo.
pub(crate) fn help(root: &Path) -> AccessHelp {
    let directories = [
        "etc/udev/rules.d",
        "usr/local/lib/udev/rules.d",
        "usr/lib/udev/rules.d",
    ];
    let rule_installed = directories
        .iter()
        .any(|directory| root.join(directory).join(UDEV_RULE).exists());
    let command = if rule_installed {
        RELOAD.to_owned()
    } else {
        install()
    };
    AccessHelp {
        rule_installed,
        command,
    }
}

/// `printf` instead of a here document, which fish does not have.
fn install() -> String {
    let lines = RULE
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let quoted: Vec<String> = lines.map(|line| format!("  '{line}' \\\n")).collect();
    format!(
        "printf '%s\\n' \\\n{}  | sudo tee /etc/udev/rules.d/{UDEV_RULE}\n{RELOAD}",
        quoted.concat()
    )
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    #[test]
    fn the_command_writes_the_rule() {
        let effective = |text: &str| -> Vec<String> {
            let lines = text
                .lines()
                .filter(|l| !l.is_empty() && !l.starts_with('#'));
            lines.map(str::to_owned).collect()
        };
        assert!(!RULE.contains('\''), "it is quoted with this sign");
        let command = install();
        let (print, rest) = command.split_once("  | sudo tee").unwrap();
        assert!(rest.contains(RELOAD));
        let print = print.trim_end().trim_end_matches('\\');
        for shell in ["sh", "bash", "zsh", "fish"] {
            // Not every computer has all of them.
            let Ok(output) = Command::new(shell).args(["-c", print]).output() else {
                continue;
            };
            let text = String::from_utf8(output.stdout).unwrap();
            assert_eq!(effective(&text), effective(RULE), "{shell}");
        }
    }

    #[test]
    fn an_installed_rule_is_only_reloaded() {
        assert!(!help(Path::new("/nonexistent")).rule_installed);
        assert!(!RELOAD.contains("tee"));
    }
}
