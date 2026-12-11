use std::fmt;
use std::ops::BitOr;

use unicode_width::UnicodeWidthChar;

use crate::role::Role;

/// How text is set beside its role: bold, italic, struck through, underlined, any of them with `|`, or none by default; the caller maps it as it maps the role.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
// One bit each, so a text cell stays 8 bytes.
pub struct Emphasis(u8);

impl Emphasis {
    /// Set in bold.
    pub const BOLD: Self = Self(1);
    /// Set in italic.
    pub const ITALIC: Self = Self(2);
    /// Struck through.
    pub const STRIKETHROUGH: Self = Self(4);
    /// Underlined.
    pub const UNDERLINE: Self = Self(8);

    /// Whether the text is set in bold.
    pub const fn is_bold(self) -> bool {
        self.0 & Self::BOLD.0 != 0
    }

    /// Whether the text is set in italic.
    pub const fn is_italic(self) -> bool {
        self.0 & Self::ITALIC.0 != 0
    }

    /// Whether the text is struck through.
    pub const fn is_strikethrough(self) -> bool {
        self.0 & Self::STRIKETHROUGH.0 != 0
    }

    /// Whether the text is underlined.
    pub const fn is_underline(self) -> bool {
        self.0 & Self::UNDERLINE.0 != 0
    }
}

impl BitOr for Emphasis {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl fmt::Debug for Emphasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Emphasis")
            .field("bold", &self.is_bold())
            .field("italic", &self.is_italic())
            .field("strikethrough", &self.is_strikethrough())
            .field("underline", &self.is_underline())
            .finish()
    }
}

/// What text is written with: a role and an emphasis.
///
/// A role alone is a style without emphasis, so [`Canvas::text`](crate::Canvas::text) takes either.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Style<R> {
    /// The role the text is drawn in.
    pub role: R,
    /// How the text is set: see [`Emphasis`].
    pub emphasis: Emphasis,
}

impl<R: Role> From<R> for Style<R> {
    fn from(role: R) -> Self {
        Self { role, emphasis: Emphasis::default() }
    }
}

/// Columns `text` takes once drawn: control and zero-width characters are left out, wide characters count two.
pub fn text_width(text: &str) -> usize {
    letters(text).map(|letter| usize::from(letter.width)).sum()
}

/// A character of text and the columns it takes, 1 or 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Letter {
    pub(crate) char: char,
    pub(crate) width: u8,
}

/// The characters of `text` a cell can hold; anything else would break the column count of its row.
pub(crate) fn letters(text: &str) -> impl Iterator<Item = Letter> {
    text.chars().filter_map(|char| match char.width() {
        Some(1) => Some(Letter { char, width: 1 }),
        Some(2) => Some(Letter { char, width: 2 }),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::role::tests::Part;

    #[test]
    fn text_width_counts_wide_characters_twice() {
        assert_eq!(text_width("a漢b"), 4);
    }

    #[test]
    fn text_width_leaves_out_control_and_zero_width_characters() {
        assert_eq!(text_width("a\u{1b}[31m\tb\u{301}\u{200b}\n"), 6);
    }

    #[test]
    fn letters_drop_what_a_cell_cannot_hold() {
        let chars: String = letters("e\u{301}\u{7}x").map(|letter| letter.char).collect();

        assert_eq!(chars, "ex");
    }

    /// Bold, italic, struck through, underlined.
    fn flags(emphasis: Emphasis) -> [bool; 4] {
        [emphasis.is_bold(), emphasis.is_italic(), emphasis.is_strikethrough(), emphasis.is_underline()]
    }

    #[test]
    fn emphasis_is_none_of_them_by_default() {
        let none = Emphasis::default();

        assert_eq!(flags(none), [false; 4]);
    }

    #[test]
    fn each_emphasis_sets_its_own_flag_alone() {
        assert_eq!(
            [Emphasis::BOLD, Emphasis::ITALIC, Emphasis::STRIKETHROUGH, Emphasis::UNDERLINE].map(flags),
            [[true, false, false, false], [false, true, false, false], [false, false, true, false], [false, false, false, true]]
        );
    }

    #[test]
    fn emphases_combine_into_all_of_them() {
        let all = Emphasis::BOLD | Emphasis::ITALIC | Emphasis::STRIKETHROUGH | Emphasis::UNDERLINE;

        assert_eq!(flags(all), [true; 4]);
    }

    #[test]
    fn emphasis_debugs_as_its_flags() {
        assert_eq!(
            format!("{:?}", Emphasis::ITALIC | Emphasis::UNDERLINE),
            "Emphasis { bold: false, italic: true, strikethrough: false, underline: true }"
        );
    }

    #[test]
    fn a_role_alone_is_a_style_without_emphasis() {
        assert_eq!(Style::from(Part::Label), Style { role: Part::Label, emphasis: Emphasis::default() });
    }
}
