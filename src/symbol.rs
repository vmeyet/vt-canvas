use crate::glyph::GlyphSet;

/// A figure on one cell: a node too small for an outline, or a step of a scale.
///
/// Only `● ○` are East Asian ambiguous, as box drawing is; a terminal that draws them two columns wide needs [`GlyphSet::Ascii`].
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
    /// `○`, `.` in ASCII, so `***..` reads as a scale: a step not reached.
    SmallRing,
}

impl Symbol {
    #[cfg(test)]
    pub(crate) const ALL: &[Self] = &[Self::Dot, Self::RingedDot, Self::FilledDiamond, Self::SmallDot, Self::SmallRing];

    pub(crate) const fn glyph(self, glyphs: GlyphSet) -> char {
        match self {
            Self::Dot => glyphs.pick('⬤', '*'),
            Self::RingedDot => glyphs.pick('◉', '@'),
            Self::FilledDiamond => glyphs.pick('⬥', '?'),
            Self::SmallDot => glyphs.pick('●', '*'),
            Self::SmallRing => glyphs.pick('○', '.'),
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
            Symbol::SmallRing => 4,
        };

        assert_eq!(Symbol::ALL.iter().map(|&symbol| place(symbol)).collect::<Vec<_>>(), (0..5).collect::<Vec<_>>());
    }
}
