//! Links over areas of the canvas: a URL the caller writes as a terminal hyperlink, kept beside the cells so a canvas without one pays nothing per cell.

use std::num::NonZeroU16;
use std::ops::Range;
use std::sync::Arc;

use super::{Canvas, Error};
use crate::geometry::Rect;
use crate::role::Role;

/// Most distinct URLs [`Canvas::link`] accepts on one canvas; linking a URL again does not count.
pub const MAX_URLS: usize = 1_000;
/// Longest URL [`Canvas::link`] accepts, in bytes.
pub const MAX_URL_LENGTH: usize = 2_048;

/// Which of the canvas's URLs a cell links to, counted from 1 so that `Option<Link>` stays 2 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Link(NonZeroU16);

/// The canvas's URLs, each kept once, and the link over each cell.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Links {
    urls: Vec<Arc<str>>,
    /// Empty until the first link.
    cells: Vec<Option<Link>>,
}

impl Links {
    /// The link over the cell at `index`.
    pub(super) fn at(&self, index: usize) -> Option<Link> {
        self.cells.get(index).copied().flatten()
    }

    pub(super) fn url(&self, link: Link) -> Arc<str> {
        Arc::clone(&self.urls[usize::from(link.0.get()) - 1])
    }

    /// The link to `url`, the one already kept when the canvas has it.
    fn keep(&mut self, url: &str) -> Result<Link, Error> {
        if url.len() > MAX_URL_LENGTH {
            return Err(Error::UrlTooLong { length: url.len() });
        }
        let index = match self.urls.iter().position(|kept| **kept == *url) {
            Some(index) => index,
            None if self.urls.len() < MAX_URLS => {
                self.urls.push(Arc::from(url));
                self.urls.len() - 1
            }
            None => return Err(Error::TooManyUrls),
        };
        Ok(Link(NonZeroU16::MIN.saturating_add(index as u16)))
    }

    /// The links over every cell of a canvas of `count` cells, made on the first link.
    fn cells_mut(&mut self, count: usize) -> &mut [Option<Link>] {
        if self.cells.is_empty() {
            self.cells = vec![None; count];
        }
        &mut self.cells
    }
}

impl<R: Role> Canvas<R> {
    /// Links every cell of `area` to `url`, cut at the edges, for the caller to write as a terminal hyperlink; see [`Run::url`](super::Run::url).
    ///
    /// The link stays under whatever is drawn on the cells before or after; a later link over a cell replaces it.
    /// The URL is handed back as given: the caller checks it before writing it to a terminal.
    /// A canvas takes up to [`MAX_URLS`] distinct URLs of up to [`MAX_URL_LENGTH`] bytes each.
    pub fn link(&mut self, area: Rect, url: &str) -> Result<(), Error> {
        let link = self.links.keep(url)?;
        let width = usize::from(self.width);
        let columns = clipped(area.x, area.width, self.width);
        let cells = self.links.cells_mut(self.cells.len());
        for y in clipped(area.y, area.height, self.height) {
            cells[y * width..][columns.clone()].fill(Some(link));
        }
        Ok(())
    }
}

/// The cells from `start`, `length` of them, that are before `end`.
fn clipped(start: u16, length: u16, end: u16) -> Range<usize> {
    usize::from(start.min(end))..usize::from(start.saturating_add(length).min(end))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Run;
    use crate::canvas::tests::canvas;
    use crate::geometry::Point;
    use crate::glyph::GlyphSet;
    use crate::role::tests::Part;
    use crate::text::Emphasis;

    /// Each run as its text and its URL.
    fn links(canvas: &Canvas<Part>) -> Vec<Vec<(String, Option<String>)>> {
        canvas
            .rows(GlyphSet::Unicode)
            .map(|runs| runs.into_iter().map(|run| (run.text, run.url.as_deref().map(str::to_owned))).collect())
            .collect()
    }

    fn linked(text: &str, url: Option<&str>) -> (String, Option<String>) {
        (text.to_owned(), url.map(str::to_owned))
    }

    #[test]
    fn rows_split_where_the_link_changes() {
        let mut canvas = canvas(5, 1);
        canvas.text(Point::new(0, 0), "abcde", Part::Label);

        canvas.link(Rect::new(1, 0, 2, 1), "https://a.example").unwrap();
        canvas.link(Rect::new(3, 0, 1, 1), "https://b.example").unwrap();

        assert_eq!(
            links(&canvas),
            [[linked("a", None), linked("bc", Some("https://a.example")), linked("d", Some("https://b.example")), linked("e", None)]]
        );
    }

    #[test]
    fn a_link_covers_every_row_of_its_area_and_stays_under_later_drawings() {
        let mut canvas = canvas(3, 3);
        canvas.link(Rect::new(1, 1, 2, 2), "https://a.example").unwrap();

        canvas.text(Point::new(0, 1), "abc", Part::Label);

        let url = Some("https://a.example");
        assert_eq!(
            links(&canvas),
            [vec![linked("   ", None)], vec![linked("a", None), linked("bc", url)], vec![linked(" ", None), linked("  ", url)]]
        );
    }

    #[test]
    fn a_later_link_replaces_an_earlier_one_on_the_cells_they_share() {
        let mut canvas = canvas(3, 1);
        canvas.link(Rect::new(0, 0, 3, 1), "https://a.example").unwrap();

        canvas.link(Rect::new(1, 0, 1, 1), "https://b.example").unwrap();

        assert_eq!(
            links(&canvas),
            [[linked(" ", Some("https://a.example")), linked(" ", Some("https://b.example")), linked(" ", Some("https://a.example"))]]
        );
    }

    #[test]
    fn two_areas_linked_to_one_url_read_as_one_run() {
        let mut canvas = canvas(2, 1);

        canvas.link(Rect::new(0, 0, 1, 1), "https://a.example").unwrap();
        canvas.link(Rect::new(1, 0, 1, 1), "https://a.example").unwrap();

        assert_eq!(links(&canvas), [[linked("  ", Some("https://a.example"))]]);
    }

    #[test]
    fn a_link_past_the_edges_is_cut_there() {
        let mut canvas = canvas(2, 2);

        canvas.link(Rect::new(1, 1, u16::MAX, u16::MAX), "https://a.example").unwrap();
        canvas.link(Rect::new(5, 5, 1, 1), "https://b.example").unwrap();

        assert_eq!(links(&canvas), [vec![linked("  ", None)], vec![linked(" ", None), linked(" ", Some("https://a.example"))]]);
    }

    #[test]
    fn a_canvas_without_links_reads_runs_without_one() {
        let mut canvas = canvas(2, 1);

        canvas.text(Point::new(0, 0), "ab", Part::Label);

        let runs: Vec<Run<Part>> = canvas.rows(GlyphSet::Unicode).flatten().collect();
        assert_eq!(runs, [Run { text: "ab".to_owned(), role: Part::Label, background: None, emphasis: Emphasis::default(), url: None }]);
    }

    #[test]
    fn a_url_at_the_length_limit_is_accepted() {
        let mut canvas = canvas(1, 1);

        assert_eq!(canvas.link(Rect::new(0, 0, 1, 1), &"a".repeat(MAX_URL_LENGTH)), Ok(()));
    }

    #[test]
    fn a_url_over_the_length_limit_is_refused() {
        let mut canvas = canvas(1, 1);

        assert_eq!(
            canvas.link(Rect::new(0, 0, 1, 1), &"a".repeat(MAX_URL_LENGTH + 1)),
            Err(Error::UrlTooLong { length: MAX_URL_LENGTH + 1 })
        );
        assert_eq!(links(&canvas), [[linked(" ", None)]]);
    }

    fn canvas_with_every_link() -> Canvas<Part> {
        let mut canvas = canvas(1, 1);
        for index in 0..MAX_URLS {
            canvas.link(Rect::new(0, 0, 1, 1), &format!("https://{index}.example")).unwrap();
        }
        canvas
    }

    #[test]
    fn a_canvas_at_the_link_limit_reads_its_last_url() {
        let canvas = canvas_with_every_link();

        assert_eq!(links(&canvas), [[linked(" ", Some(&format!("https://{}.example", MAX_URLS - 1)))]]);
    }

    #[test]
    fn a_url_over_the_link_limit_is_refused_but_a_kept_one_is_not() {
        let mut canvas = canvas_with_every_link();

        assert_eq!(canvas.link(Rect::new(0, 0, 1, 1), "https://new.example"), Err(Error::TooManyUrls));
        assert_eq!(canvas.link(Rect::new(0, 0, 1, 1), "https://0.example"), Ok(()));
    }
}
