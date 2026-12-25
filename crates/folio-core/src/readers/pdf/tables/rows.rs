//! The rows and cells of a table.

use hayro_interpret::kurbo::Rect;

use super::columns::Columns;
use super::contents::{has_page_numbers, is_boxed_contents};
use super::grow::band;
use super::levels::Candidate;
use super::split::{by_full_lines, by_lines, ruled_only_at_header};
use super::verdict::{
    Outline, crosses_divider, has_drawing, has_indented_code, has_inner_rule, has_unreadable,
    holds_image, is_listing, is_over_picture,
};
use super::whole::covers;
use super::{Found, Page};
use crate::captions::is_table_caption;
use crate::readers::pdf::figures::runs::is_shown;

/// The levels of a table and where its columns split.
pub struct Grid<'a> {
    pub levels: &'a [f64],
    pub columns: Columns,
}

/// How far from a table its caption may be, in body sizes.
const CAPTION_REACH: f64 = 3.0;

pub type Row = Vec<Vec<usize>>;

/// What the grid of some levels turns out to be.
pub enum Outcome {
    Table(Found),
    /// Something else ruled like a table, which stays as it is.
    Other,
    /// Not enough for a table; one may still start further down.
    Nothing,
}

/// What `grid` is.
pub fn assemble(
    page: &Page<'_>,
    candidate: &Candidate,
    inside: &[usize],
    grid: Grid<'_>,
) -> Outcome {
    let rows = banded(page, inside, &grid);
    let Some((first, last)) = bounds(page, &rows, &grid) else {
        return Outcome::Nothing;
    };
    let (y0, y1) = (grid.levels[first], grid.levels[last + 1]);
    let region = Rect::new(candidate.x0, y0, candidate.x1, y1);
    let rows: Vec<Row> = rows.into_iter().take(last + 1).skip(first).collect();
    if !has_enough_rows(page, &rows, grid.columns.ruled, region) {
        return Outcome::Nothing;
    }
    let table = Outline {
        region,
        levels: &grid.levels[first..=last + 1],
        seps: &grid.columns.seps,
    };
    judged(page, rows, &grid.columns, table)
}

/// The first and last of `rows` that may start and end a table: two cells
/// filled and, when the columns are drawn, a divider through the band.
fn bounds(page: &Page<'_>, rows: &[Row], grid: &Grid<'_>) -> Option<(usize, usize)> {
    let bounding = |at: &usize| {
        let band = (grid.levels[*at], grid.levels[*at + 1]);
        filled(page, &rows[*at]) >= 2 && (!grid.columns.ruled || divided(page, grid, band))
    };
    let first = (0..rows.len()).find(bounding)?;
    Some((first, (0..rows.len()).rfind(bounding)?))
}

/// Whether some divider of `grid` is drawn over half of the height from
/// `y0` to `y1`, or more, in one piece or several.
fn divided(page: &Page<'_>, grid: &Grid<'_>, (y0, y1): (f64, f64)) -> bool {
    let half = (y1 - y0) / 2.0;
    let mut seps = grid.columns.seps.iter();
    seps.any(|&sep| covers(page, sep, (y0, y1)) >= half)
}

/// The row of each band of `grid`.
fn banded(page: &Page<'_>, inside: &[usize], grid: &Grid<'_>) -> Vec<Row> {
    let bands = grid.levels.windows(2);
    let row = |pair: &[f64]| {
        row(
            page,
            band(page, inside, pair[0], pair[1]),
            &grid.columns.seps,
        )
    };
    bands.map(row).collect()
}

/// The table of `rows`, rebuilt or to be drawn, unless it is something else.
fn judged(page: &Page<'_>, rows: Vec<Row>, columns: &Columns, table: Outline<'_>) -> Outcome {
    let merged = has_inner_rule(page, &table);
    let other = || merged || is_listing(page, &rows) || is_boxed_contents(page, &rows);
    let ruled_over = has_drawing(page, table.region) || is_over_picture(page, table.region);
    if ruled_over || has_page_numbers(page, &rows) || !columns.ruled && other() {
        return Outcome::Other;
    }
    let doubt = merged || is_doubtful(page, &rows, columns, table.region);
    let rows = (!doubt).then(|| told_apart(page, rows, columns.ruled));
    let rows = rows.flatten();
    let rows = rows.filter(|rows| !has_indented_code(page, rows));
    let region = table.region;
    Outcome::Table(Found { region, rows })
}

/// Whether something of the table of `rows` would be lost in rebuilding it.
fn is_doubtful(page: &Page<'_>, rows: &[Row], columns: &Columns, region: Rect) -> bool {
    columns.partial
        || crosses_divider(page, rows, &columns.seps)
        || holds_image(page, region)
        || has_unreadable(page, rows)
}

/// Whether half of `rows`, and two at least, fill two cells; one is enough
/// with a drawn divider and a caption next to the table.
fn has_enough_rows(page: &Page<'_>, rows: &[Row], ruled: bool, region: Rect) -> bool {
    let paired = rows.iter().filter(|row| filled(page, row) >= 2).count();
    let alone = paired == 1 && ruled && is_named(page, region);
    (paired >= 2 || alone) && paired * 2 >= rows.len()
}

/// Whether a table caption is close above or below `region`.
fn is_named(page: &Page<'_>, region: Rect) -> bool {
    let reach = page.body * CAPTION_REACH;
    let near = |y: f64| {
        (0.0..=reach).contains(&(region.y0 - y)) || (0.0..=reach).contains(&(y - region.y1))
    };
    let mut runs = page.runs.iter();
    runs.any(|run| is_table_caption(&run.text) && near(run.y))
}

/// `rows` with those no rule tells apart split by their lines; `None` when
/// they cannot be.
fn told_apart(page: &Page<'_>, rows: Vec<Row>, ruled: bool) -> Option<Vec<Row>> {
    if ruled {
        return Some(by_full_lines(page, rows));
    }
    if !ruled_only_at_header(page, &rows) {
        return Some(rows);
    }
    by_lines(page, &rows)
}

/// The glyphs of one band, each in the column of its middle, in content
/// order.
fn row(page: &Page<'_>, band: &[usize], seps: &[f64]) -> Row {
    let mut cells: Row = vec![Vec::new(); seps.len() + 1];
    let mut indexes = band.to_vec();
    indexes.sort_unstable();
    for index in indexes {
        let glyph = &page.glyphs[index];
        let middle = (glyph.x + glyph.end) / 2.0;
        cells[seps.iter().filter(|&&sep| middle > sep).count()].push(index);
    }
    cells
}

/// How many cells of `row` show something.
pub fn filled(page: &Page<'_>, row: &Row) -> usize {
    row.iter().filter(|cell| shows(page, cell)).count()
}

pub fn shows(page: &Page<'_>, cell: &[usize]) -> bool {
    cell.iter().any(|&i| is_shown(&page.glyphs[i]))
}
