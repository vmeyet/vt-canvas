/// The corners [`Canvas::frame`](crate::Canvas::frame) draws.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Corner {
    /// `┌ ┐ └ ┘`
    #[default]
    Square,
    /// `╭ ╮ ╰ ╯`, square when the frame is not light, dashed or dotted, as Unicode has no other arc.
    Rounded,
}
