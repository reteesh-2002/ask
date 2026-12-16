use iced::{Color, Theme, theme::Palette};
use std::{env, fs, path::PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ink {
    pub bg: Color,
    pub fg: Color,
    pub card: Color,
    pub accent: Color,
    pub on: Color,
    pub muted: Color,
    pub line: Color,
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::from_rgb(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
    )
}
fn contrast(a: Color, b: Color) -> f32 {
    fn lum(c: Color) -> f32 {
        let [r, g, b, _] = c.into_linear();
        0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
    }
    let ratio = lum(a) / lum(b);
    ratio.max(1. / ratio)
}
fn readable(bg: Color, c: Color) -> Color {
    if contrast(bg, c) >= 4.5 {
        c
    } else if contrast(bg, Color::BLACK) > contrast(bg, Color::WHITE) {
        Color::BLACK
    } else {
        Color::WHITE
    }
}
impl Ink {
    fn new(bg: Color, fg: Color, card: Color, accent: Color, on: Color) -> Self {
        let fg = readable(bg, fg);
        let card = if contrast(card, fg) >= 4.5 && contrast(card, bg) < 2. {
            card
        } else {
            bg
        };
        let muted = mix(bg, fg, 0.72);
        let muted = if contrast(card, muted).min(contrast(bg, muted)) >= 4.5 {
            muted
        } else {
            fg
        };
        let accent = if contrast(bg, accent).min(contrast(card, accent)) >= 3. {
            accent
        } else {
            fg
        };
        Self {
            bg,
            fg,
            card,
            accent,
            on: readable(accent, on),
            muted,
            line: mix(card, fg, 0.15),
        }
    }
    pub fn neutral() -> Self {
        let p = Palette::DARK;
        Self::new(
            p.background,
            p.text,
            mix(p.background, p.text, 0.06),
            p.text,
            p.background,
        )
    }
    fn parse(css: &str) -> Option<Self> {
        let get = |key: &str| {
            css.lines().rev().find_map(|line| {
                let mut tokens = line.trim().strip_suffix(';')?.split_whitespace();
                if tokens.next()? != "@define-color" || tokens.next()? != key {
                    return None;
                }
                let raw = tokens.next()?.strip_prefix('#')?;
                if raw.len() != 6 {
                    return None;
                }
                let n = u32::from_str_radix(raw, 16).ok()?;
                Some(Color::from_rgb8((n >> 16) as u8, (n >> 8) as u8, n as u8))
            })
        };
        Some(Self::new(
            get("window_bg_color")?,
            get("window_fg_color")?,
            get("card_bg_color")?,
            get("accent_bg_color")?,
            get("accent_fg_color")?,
        ))
    }
    pub fn load() -> Option<Self> {
        let config = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))?;
        let path = config.join("gtk-4.0/noctalia.css");
        if fs::metadata(&path).ok()?.len() > 262144 {
            return None;
        }
        Self::parse(&fs::read_to_string(path).ok()?)
    }
    pub fn theme(self) -> Theme {
        Theme::custom(
            "Desktop",
            Palette {
                background: self.bg,
                text: self.fg,
                primary: self.accent,
                success: self.accent,
                warning: self.accent,
                danger: self.accent,
            },
        )
    }
}
#[test]
fn contrast_and_incomplete_updates() {
    assert!(Ink::parse("@define-color window_bg_color #ffaaff;").is_none());
    for (bg, fg) in [
        ("ffffff", "000000"),
        ("181818", "eeeeee"),
        ("777777", "777777"),
    ] {
        let css = format!(
            "@define-color window_bg_color #{bg};\n@define-color window_fg_color #{fg};\n@define-color card_bg_color #{bg};\n@define-color accent_bg_color #eeeeee;\n@define-color accent_fg_color #eeeeee;"
        );
        let p = Ink::parse(&css).unwrap();
        for (a, b) in [(p.bg, p.fg), (p.card, p.muted), (p.accent, p.on)] {
            assert!(contrast(a, b) >= 4.5)
        }
    }
}
