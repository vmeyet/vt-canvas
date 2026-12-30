use crate::glyph::GlyphSet;

/// A figure on one cell: a node too small for an outline, a step of a scale, or the sign of a count.
///
/// Only `● ◐ ○ ×` are East Asian ambiguous, as box drawing is; a terminal that draws them two columns wide needs [`GlyphSet::Ascii`].
/// `◆` is too, so the set takes the medium diamond.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Symbol {
    /// `⬤`, `*` in ASCII: wider than its cell in many fonts, so it needs a space beside it.
    Dot,
    /// `◉`, `@` in ASCII: a dot inside a ring.
    RingedDot,
    /// `⬥`, `?` in ASCII.
    FilledDiamond,
    /// `●`, `*` in ASCII: a dot within its cell, a step reached on a scale such as `●●●○○`.
    SmallDot,
    /// `◐`, `o` in ASCII, between `*` and `.` in size, as `+` would read as a junction: a step half reached.
    SmallHalfDot,
    /// `○`, `.` in ASCII, so `***..` reads as a scale: a step not reached.
    SmallRing,
    /// `×`, `x` in ASCII: how many times, the number written after it as text.
    Times,
}

impl Symbol {
    #[cfg(test)]
    pub(crate) const ALL: &[Self] =
        &[Self::Dot, Self::RingedDot, Self::FilledDiamond, Self::SmallDot, Self::SmallHalfDot, Self::SmallRing, Self::Times];

    pub(crate) const fn glyph(self, glyphs: GlyphSet) -> char {
        match self {
            Self::Dot => glyphs.pick('⬤', '*'),
            Self::RingedDot => glyphs.pick('◉', '@'),
            Self::FilledDiamond => glyphs.pick('⬥', '?'),
            Self::SmallDot => glyphs.pick('●', '*'),
            Self::SmallHalfDot => glyphs.pick('◐', 'o'),
            Self::SmallRing => glyphs.pick('○', '.'),
            Self::Times => glyphs.pick('×', 'x'),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fails to build when a symbol is added, so that it is added to `Symbol::ALL` too.
    #[test]
    fn every_symbol_is_listed_once_in_order() {
        let place = |symbol| match symbol {
            Symbol::Dot => 0,
            Symbol::RingedDot => 1,
            Symbol::FilledDiamond => 2,
            Symbol::SmallDot => 3,
            Symbol::SmallHalfDot => 4,
            Symbol::SmallRing => 5,
            Symbol::Times => 6,
        };

        assert_eq!(Symbol::ALL.iter().map(|&symbol| place(symbol)).collect::<Vec<_>>(), (0..7).collect::<Vec<_>>());
    }
}
