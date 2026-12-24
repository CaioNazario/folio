//! Where the prose of the pages starts: a printed book mirrors its margins,
//! so odd and even pages each have their own.

use std::collections::BTreeMap;

use super::super::super::code::is_code;
use super::super::super::continuation::start_of;
use super::super::super::lines::Line;

/// With fewer pages of a side, there is no margin to tell.
const MIN_PAGES: usize = 3;

/// The margin of the pages of each side, in points.
pub struct Margins([f64; 2]);

impl Margins {
    /// The margins of a document whose pages have these lines.
    pub fn of(pages: &[Vec<Line>]) -> Self {
        match [0, 1].map(|side| margin_of(pages.iter().skip(side).step_by(2))) {
            [Some(first), Some(second)] => Self([first, second]),
            _ => Self([0.0; 2]),
        }
    }

    /// How far right the lines of page `from` go to sit as on page `to`.
    pub fn shift(&self, from: usize, to: usize) -> f64 {
        self.0[to % 2] - self.0[from % 2]
    }
}

/// The most common start of the lines of prose of `pages`, in whole
/// points; the leftmost of a tie.
fn margin_of<'a>(pages: impl Iterator<Item = &'a Vec<Line>>) -> Option<f64> {
    let mut starts: BTreeMap<i64, usize> = BTreeMap::new();
    let mut counted = 0;
    for page in pages {
        let prose = page.iter().filter(|line| !is_code(line));
        let found: Vec<f64> = prose.map(start_of).filter(|x| x.is_finite()).collect();
        counted += usize::from(!found.is_empty());
        for start in found {
            *starts.entry(start.round() as i64).or_default() += 1;
        }
    }
    let common = starts.into_iter().rev().max_by_key(|&(_, count)| count);
    common
        .filter(|_| counted >= MIN_PAGES)
        .map(|(start, _)| start as f64)
}
