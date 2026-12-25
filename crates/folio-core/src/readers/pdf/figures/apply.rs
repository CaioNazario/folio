//! The figures of a page, put into its content.

use hayro_interpret::kurbo::{Point, Rect};

use super::draw::Drawer;
use super::region::Figure;
use super::runs::{Run, SAME_ROW, is_shown, runs_of};
use crate::readers::pdf::glyphs::{Glyph, PageContent};
use crate::readers::pdf::images::PageImage;

/// Draws the `figures` of the page at `index`, takes out of the text what
/// they hold and puts each by its caption. A figure that could not be drawn
/// stays as text.
pub fn place(page: &mut PageContent, figures: Vec<Figure>, drawer: &Drawer<'_>, index: usize) {
    let regions: Vec<Rect> = figures.iter().map(|figure| figure.region).collect();
    let both = figures.into_iter().zip(drawer.draw(index, &regions));
    let drawn: Vec<(Figure, PageImage)> = both
        .filter_map(|(figure, image)| Some((figure, image?)))
        .collect();
    let alts: Vec<String> = drawn.iter().map(|d| alt_of(page, d.0.region)).collect();
    let regions: Vec<Rect> = drawn.iter().map(|d| d.0.region).collect();
    take_out(page, &regions);
    for ((figure, image), alt) in drawn.into_iter().zip(alts) {
        put(page, &figure, PageImage { alt, ..image });
    }
    page.images.sort_by_key(|image| image.after);
}

/// Adds `image` before the caption of `figure`, or after it when the figure
/// is below.
fn put(page: &mut PageContent, figure: &Figure, mut image: PageImage) {
    let caption = page
        .glyphs
        .iter()
        .position(|g| (g.x, g.y) == figure.caption);
    let after_it = usize::from(figure.below);
    image.after = caption.map_or(page.glyphs.len(), |at| at + after_it);
    page.images.push(image);
}

/// Whether `glyph` is in `region`, told by the middle of its letter.
fn holds(region: Rect, glyph: &Glyph) -> bool {
    let middle = Point::new((glyph.x + glyph.end) / 2.0, glyph.y - glyph.size * 0.3);
    region.contains(middle)
}

/// The text in `region`: a line for each of its rows.
fn alt_of(page: &PageContent, region: Rect) -> String {
    let inside = page
        .glyphs
        .iter()
        .filter(|g| is_shown(g) && holds(region, g));
    let glyphs: Vec<Glyph> = inside.cloned().collect();
    let runs = runs_of(&glyphs);
    let rows = runs.chunk_by(|a, b| (a.y - b.y).abs() <= SAME_ROW);
    let line = |row: &[Run]| {
        let texts: Vec<&str> = row.iter().map(|run| run.text.as_str()).collect();
        texts.join(" ")
    };
    rows.map(line).collect::<Vec<_>>().join("\n")
}

/// Removes from `page` the text and the images in any of `regions`.
fn take_out(page: &mut PageContent, regions: &[Rect]) {
    let inside = |glyph: &Glyph| regions.iter().any(|&region| holds(region, glyph));
    page.cut_lines(|line| {
        let glyphs = line.glyphs().iter().enumerate();
        let gone = glyphs.filter(|(_, glyph)| inside(glyph));
        gone.map(|(index, _)| index..index + 1).collect()
    });
    let within = |area: Rect| regions.iter().any(|region| region.contains(area.center()));
    page.images.retain(|image| !within(image.area));
}
