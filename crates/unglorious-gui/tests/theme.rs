//! Text stays readable: WCAG 2 asks for a contrast of 4.5, and of 3 for the
//! outlines of controls and the focus.

use std::path::Path;

type Colour = [f64; 3];

/// The two values of a colour in Theme.qml, dark first.
fn pair(theme: &str, name: &str) -> [Colour; 2] {
    let start = format!("readonly property color {name}: dark ? ");
    let line = theme
        .lines()
        .find_map(|line| line.trim().strip_prefix(&start));
    let line = line.unwrap_or_else(|| panic!("no colour {name}"));
    let mut colours = line
        .split('"')
        .filter(|part| part.starts_with('#'))
        .map(parse);
    [colours.next().unwrap(), colours.next().unwrap()]
}

fn parse(hex: &str) -> Colour {
    let part = |i: usize| f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
    [part(1), part(3), part(5)]
}

fn luminance(colour: Colour) -> f64 {
    let f = |v: f64| {
        let v = v.min(1.0);
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(colour[0]) + 0.7152 * f(colour[1]) + 0.0722 * f(colour[2])
}

fn contrast(a: Colour, b: Colour) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn times(colour: Colour, factor: f64) -> Colour {
    colour.map(|v| v * factor)
}

fn theme() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml/Theme.qml");
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn text_has_contrast_on_every_surface() {
    let theme = theme();
    let mut weak = Vec::new();
    // The gradients of the surfaces reach from the first to the second factor.
    let surfaces = [
        ("desk", [0.92, 1.12]),
        ("panel", [0.9, 1.25]),
        ("raised", [0.92, 1.16]),
        ("well", [0.74, 1.0]),
    ];
    for text in ["ink", "muted", "warning"] {
        for (surface, factors) in surfaces {
            // Quiet text is never on a raised part, a warning only on the panel.
            if surface == "raised" && text != "ink" || surface != "panel" && text == "warning" {
                continue;
            }
            for mode in 0..2 {
                // The light theme changes less, but its desk is darker at the corners.
                let light = [if surface == "desk" { 0.86 } else { 0.9 }, 1.04];
                let factors = if mode == 1 { light } else { factors };
                for factor in factors {
                    let behind = times(pair(&theme, surface)[mode], factor);
                    let value = contrast(pair(&theme, text)[mode], behind);
                    if value < 4.5 {
                        weak.push(format!(
                            "{text} on {surface} * {factor}, {mode}: {value:.2}"
                        ));
                    }
                }
            }
        }
    }
    for (text, surface) in [
        ("textOnCapMark", "capMark"),
        ("legend", "cap"),
        ("legend", "capAlt"),
    ] {
        for mode in 0..2 {
            let value = contrast(pair(&theme, text)[mode], pair(&theme, surface)[mode]);
            if value < 4.5 {
                weak.push(format!("{text} on {surface}, {mode}: {value:.2}"));
            }
        }
    }
    assert_eq!(weak, Vec::<String>::new());
}

/// The main button has the colour of the keyboard, so any colour can be behind its text.
#[test]
fn the_main_button_is_readable_in_every_colour() {
    let theme = theme();
    let limit = theme.split("luminance(light) > ").nth(1).unwrap();
    let limit: f64 = limit.lines().next().unwrap().parse().unwrap();
    let steps = (0..=255).step_by(15).map(|v| f64::from(v) / 255.0);
    let steps: Vec<f64> = steps.collect();
    let mut lowest = f64::MAX;
    for &r in &steps {
        for &g in &steps {
            for &b in &steps {
                let fill = [r, g, b];
                let bright = luminance(fill) > limit;
                let text = if bright { [0.0; 3] } else { [1.0; 3] };
                // Bright ones only get brighter, dark ones only darker.
                lowest = lowest.min(contrast(text, fill));
            }
        }
    }
    assert!(lowest >= 4.5, "{lowest:.2}");
}
