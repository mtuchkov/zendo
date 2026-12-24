use super::{Color, THEMES, Theme, blend, mix, pulse};
use std::time::Duration;

// ATTN-3: the pulse of a blinking button goes from 0 to 1 in 1 s and back to 0 in 2 s, smoothly.
#[test]
fn the_pulse_goes_from_0_to_1_and_back_in_2_s() {
    let at = |ms: u64| pulse(Duration::from_millis(ms));
    assert!(at(0).abs() < 1e-6);
    assert!((at(1000) - 1.0).abs() < 1e-6);
    assert!(at(2000).abs() < 1e-6);
    assert!((at(500) - 0.5).abs() < 1e-6);
    let rise: Vec<f32> = (0..=20).map(|i| at(50 * i)).collect();
    assert!(
        rise.windows(2).all(|w| w[0] < w[1]),
        "rises in the first second: {rise:?}"
    );
}

// ATTN-3: a mix of two colors.
#[test]
fn mix_gives_the_ends_and_the_middle() {
    let (a, b) = (Color::Rgb(0, 0, 0), Color::Rgb(200, 100, 50));
    assert_eq!(mix(a, b, 0.0), a);
    assert_eq!(mix(a, b, 1.0), b);
    assert_eq!(mix(a, b, 0.5), Color::Rgb(100, 50, 25));
    assert_eq!(mix(a, b, 2.0), b, "k stays in 0 to 1");
    assert_eq!(
        mix(Color::Reset, b, 0.4),
        Color::Reset,
        "no RGB: the nearer end"
    );
    assert_eq!(mix(Color::Reset, b, 0.6), b);
}

// FLOAT-16: each theme has a float color of its own, not the color of the note or of the side panes.
#[test]
fn each_theme_has_a_float_color_of_its_own() {
    for t in THEMES {
        assert!(t.float != t.bg && t.float != t.panel, "{}", t.name);
    }
}

// CLAUDE-32: the third accent is a color of its own, and the text of a button reads on it.
#[test]
fn each_theme_has_a_third_accent_of_its_own() {
    for t in THEMES.into_iter().chain(THEMES.iter().map(Theme::on_float)) {
        assert!(
            ![t.acc, t.acc2, t.fg, t.dim].contains(&t.acc3),
            "{}",
            t.name
        );
        assert!(
            contrast(t.acc3, t.bg) >= 3.0,
            "{}: the text of the button reads",
            t.name
        );
    }
}

/// The relative luminance of an RGB color (WCAG 2).
fn luminance(c: Color) -> f64 {
    let Color::Rgb(r, g, b) = c else {
        panic!("{c:?} is not RGB")
    };
    let lin = |v: u8| {
        let s = f64::from(v) / 255.0;
        if s <= 0.039_28 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// The contrast ratio of two colors (WCAG 2): 1 to 21.
fn contrast(a: Color, b: Color) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

// FLOAT-16: the float stands out of its theme: sand, light and warm, in a dark theme; dark and warm
// in a light theme. Its text, its border and its code read on it.
#[test]
fn the_float_stands_out_of_its_theme() {
    for t in THEMES {
        let f = t.on_float();
        assert_eq!(f.bg, t.float, "{}", t.name);
        let Color::Rgb(r, g, b) = f.bg else {
            panic!("{}", t.name)
        };
        assert!(r > g && g > b, "{}: warm", t.name);
        let dark_theme = luminance(t.bg) < 0.5;
        assert_eq!(
            luminance(f.bg) > 0.5,
            dark_theme,
            "{}: light on a dark theme, dark on a light one",
            t.name
        );
        assert!(
            contrast(f.bg, t.bg) >= 3.0,
            "{}: the float stands out of the screen behind",
            t.name
        );
        assert!(contrast(f.fg, f.bg) >= 7.0, "{}: the text reads", t.name);
        assert!(
            contrast(f.dim, f.bg) >= 3.0,
            "{}: the dim text reads",
            t.name
        );
        assert!(
            contrast(f.line, f.bg) >= 1.5,
            "{}: the border shows",
            t.name
        );
        assert_ne!(f.panel, f.bg, "{}: code stands out (FLOAT-2)", t.name);
        assert!(contrast(f.fg, f.panel) >= 7.0, "{}: code reads", t.name);
    }
}

// FLOAT-16: the float of a dark theme is a light sand, #EEEAE0, the color that the user chose on
// 2026-11-17.
#[test]
fn the_float_of_a_dark_theme_is_light_sand() {
    for t in THEMES.iter().filter(|t| luminance(t.bg) < 0.5) {
        assert_eq!(t.float, Color::Rgb(0xEE, 0xEA, 0xE0), "{}", t.name);
    }
}

// TABS-6, TABS-7: the danger color of a tab outside the repository is a color of its own, and its
// name reads on the background.
#[test]
fn each_theme_has_a_danger_color_of_its_own() {
    for t in THEMES.into_iter().chain(THEMES.iter().map(Theme::on_float)) {
        assert!(
            ![t.acc, t.acc2, t.acc3, t.fg, t.dim, t.del].contains(&t.danger),
            "{}",
            t.name
        );
        assert!(
            contrast(t.danger, t.bg) >= 3.0,
            "{}: the name of the tab reads",
            t.name
        );
    }
}

/// The hue of an RGB color in degrees, 0 to 360; none for a gray.
fn hue(c: Color) -> Option<f64> {
    let Color::Rgb(r, g, b) = c else {
        panic!("{c:?} is not RGB")
    };
    let (r, g, b) = (f64::from(r), f64::from(g), f64::from(b));
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = match () {
        () if d < 1.0 => return None,
        () if max == r => (g - b) / d,
        () if max == g => (b - r) / d + 2.0,
        () => (r - g) / d + 4.0,
    };
    Some((h * 60.0).rem_euclid(360.0))
}

/// The distance of two hues around the circle, 0 to 180 degrees.
fn hue_apart(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 360.0;
    d.min(360.0 - d)
}

// TABS-22, TABS-23: the foreign color of a tab that the checkout holds but does not own is a color
// of its own, clearly other than the danger color, and the tab reads both ways: its name in the
// background color on it while the tab is active, and its name in it on the background while not.
#[test]
fn each_theme_has_a_foreign_color_other_than_the_danger_color() {
    for t in THEMES.into_iter().chain(THEMES.iter().map(Theme::on_float)) {
        assert!(
            ![t.acc, t.acc2, t.acc3, t.fg, t.dim, t.add, t.del, t.danger].contains(&t.foreign),
            "{}",
            t.name
        );
        let (foreign, danger) = (
            hue(t.foreign).expect("the foreign color has a hue"),
            hue(t.danger).expect("the danger color has a hue"),
        );
        assert!(
            hue_apart(foreign, danger) >= 30.0,
            "{}: the foreign hue {foreign:.0} is too near the danger hue {danger:.0}",
            t.name
        );
        for accent in [t.acc, t.acc2].into_iter().filter_map(hue) {
            assert!(
                hue_apart(foreign, accent) >= 30.0,
                "{}: the foreign hue {foreign:.0} is too near the tab accent {accent:.0}",
                t.name
            );
        }
        // One ratio for both ways: the name in `bg` on the foreign color, and in it on `bg`.
        assert!(
            contrast(t.foreign, t.bg) >= 4.5,
            "{}: the name of the tab reads",
            t.name
        );
    }
}

// CORE-1 (#363): the blend of the marks and of the delta is the core's own: the ends at 0 and 1,
// the middle rounded, and a colour that is not RGB counts as black, as in the delta pane.
#[test]
fn blend_mixes_rgb_and_takes_a_colour_with_no_rgb_as_black() {
    let (a, b) = (Color::Rgb(0, 100, 200), Color::Rgb(255, 0, 100));
    assert_eq!(blend(a, b, 0.0), a);
    assert_eq!(blend(a, b, 1.0), b);
    assert_eq!(blend(a, b, 0.5), Color::Rgb(128, 50, 150));
    assert_eq!(blend(Color::Reset, b, 0.4), Color::Rgb(102, 0, 40));
}
