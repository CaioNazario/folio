//! Running heads and feet, which a book leaves out (spec 08, "PDF → EPUB").

mod cut;
mod levels;
mod numbers;
mod rows;
mod rules;
#[cfg(test)]
mod tests;
mod titles;

pub use rules::has_dot_leader;

use std::collections::HashSet;
use std::ops::Range;

use super::glyphs::PageContent;
use super::lines::Line;
use super::outline::OutlineEntry;
use rows::Row;
pub use rows::Survey;

impl Survey {
    /// Takes the running heads and feet out of `pages`, whose names are
    /// `labels`. Text of theirs that is no title of the book stays once.
    pub fn leave_out(
        &self,
        pages: &mut [PageContent],
        labels: &[String],
        outline: &[OutlineEntry],
        title: Option<&str>,
    ) {
        let running = rules::running(&self.edges, labels, outline);
        let titles = titles::Titles::of(pages, &self.headings, &running, outline, title);
        let kept = titles.kept_once(&running, labels);
        remove(pages, &running, &kept, labels);
    }
}

/// Takes the `gone` rows, in page order, out of `pages`; of the `kept` ones,
/// only the label.
fn remove(pages: &mut [PageContent], gone: &[&Row], kept: &HashSet<*const Row>, labels: &[String]) {
    for here in gone.chunk_by(|a, b| a.page == b.page) {
        let number = here[0].page;
        pages[number].cut_lines(|line| cut_of(line, here, kept, &labels[number]));
    }
}

/// The glyphs of `line` to take out, given the running rows of its page.
fn cut_of(
    line: &Line,
    running: &[&Row],
    kept: &HashSet<*const Row>,
    label: &str,
) -> Vec<Range<usize>> {
    let at = |row: &&&Row| {
        row.line_ys
            .binary_search_by(|y| y.total_cmp(&line.y()))
            .is_ok()
    };
    let Some(row) = running.iter().find(at) else {
        return Vec::new();
    };
    if kept.contains(&std::ptr::from_ref(*row)) {
        return cut::label_in(line, row, label);
    }
    std::iter::once(0..line.glyph_count()).collect()
}
