//! List items told apart by the marker that starts their first line, and
//! grouped into lists.

use super::inlines::{Piece, inlines_of};
use super::lines::Line;
use crate::model::Block;
use std::convert::identity;

/// Glyphs that mark an item of an unordered list, before a space.
const BULLETS: [char; 6] = ['•', '◦', '▪', '–', '-', '*'];
/// The most digits an item number has.
const MAX_DIGITS: usize = 3;
/// An item indented more than this, in points, past the shallowest item
/// of its list nests under the item before it.
const INDENT_STEP: f64 = 2.0;

/// A block on its way to the model, or a list item that joins the list
/// around it.
pub enum Part {
    Block(Block),
    Item(Item),
}

/// A list item: how far its marker is indented, its number, and its text,
/// still with the marker.
pub struct Item {
    pub indent: f64,
    /// None for a bullet.
    pub number: Option<u32>,
    pub pieces: Vec<Piece>,
}

/// How the numbered items of a document are written.
#[derive(Clone, Copy)]
pub enum Numbering {
    /// As a list, which the first item says is ordered or not.
    ByFirstItem,
    /// As in a book: a number reads as it is on the page.
    AsPrinted,
}

/// An item and the deeper ones after it. Deeper items before the first one
/// of their list have no item.
struct Entry {
    item: Option<Item>,
    deeper: Vec<Item>,
}

/// The item marker at the start of a line.
#[derive(Debug, Clone, Copy)]
pub struct Marker {
    /// In bytes, with the spaces after the marker.
    pub len: usize,
    /// Of a number (`1.` or `1)`); none for a bullet.
    pub number: Option<u32>,
}

/// The item marker that starts `text`: a bullet or a number, then a space.
pub fn marker_of(text: &str) -> Option<Marker> {
    let bullet = text.chars().next().filter(|c| BULLETS.contains(c));
    let (len, number) = match bullet {
        Some(bullet) => (bullet.len_utf8(), None),
        None => {
            let len = number_len(text)?;
            (len, text[..len - 1].parse().ok())
        }
    };
    let rest = text[len..].strip_prefix(' ')?;
    let len = text.len() - rest.trim_start().len();
    Some(Marker { len, number })
}

/// The length of the item number that starts `text`, with its `.` or `)`.
fn number_len(text: &str) -> Option<usize> {
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    let closed = matches!(text[digits..].chars().next(), Some('.' | ')'));
    ((1..=MAX_DIGITS).contains(&digits) && closed).then_some(digits + 1)
}

/// Where the text of the item `line` starts, after its marker.
pub fn text_start(line: &Line) -> f64 {
    let pieces = line.pieces();
    let marker = pieces
        .first()
        .and_then(|p| p.text.split_whitespace().next());
    let skipped = marker.map_or(0, |marker| marker.chars().count());
    let mut written = line.glyphs().iter().filter(|g| !g.text.trim().is_empty());
    written.nth(skipped).map_or(line.x(), |glyph| glyph.x)
}

/// `pieces` without the item marker at their start.
pub fn strip_marker(mut pieces: Vec<Piece>) -> Vec<Piece> {
    let Some(first) = pieces.first_mut() else {
        return pieces;
    };
    if let Some(marker) = marker_of(&first.text) {
        first.text.replace_range(..marker.len, "");
    }
    if first.text.is_empty() {
        pieces.remove(0);
    }
    pieces
}

/// The blocks of `parts`, with consecutive items as one list.
pub fn group(parts: Vec<Part>, numbering: Numbering) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut items = Vec::new();
    for part in parts {
        match part {
            Part::Item(item) => items.push(item),
            Part::Block(block) => {
                flush(&mut blocks, &mut items, numbering);
                blocks.push(block);
            }
        }
    }
    flush(&mut blocks, &mut items, numbering);
    blocks
}

/// Ends the list being gathered in `items`, if any.
fn flush(blocks: &mut Vec<Block>, items: &mut Vec<Item>, numbering: Numbering) {
    if !items.is_empty() {
        blocks.extend(listed(std::mem::take(items), numbering));
    }
}

/// The blocks of `items`, which are not empty. A book splits them where
/// numbers and bullets take turns.
fn listed(items: Vec<Item>, numbering: Numbering) -> Vec<Block> {
    let ordered = items.first().is_some_and(|item| item.number.is_some());
    let entries = entries_of(items);
    match numbering {
        Numbering::ByFirstItem => vec![list_of(entries, ordered, numbering)],
        Numbering::AsPrinted => runs_of(entries).into_iter().flat_map(as_printed).collect(),
    }
}

/// `entries` split where a number follows a bullet, or the other way round.
/// Deeper items before the first one are a run of their own.
fn runs_of(entries: Vec<Entry>) -> Vec<Vec<Entry>> {
    let mut runs: Vec<Vec<Entry>> = Vec::new();
    for entry in entries {
        match runs.last_mut() {
            Some(run) if run.last().and_then(Entry::ordered) == entry.ordered() => run.push(entry),
            _ => runs.push(vec![entry]),
        }
    }
    runs
}

/// The blocks of a run of a book: a list, or its blocks one after the other
/// when it has no item of its own or does not count 1, 2, 3.
fn as_printed(run: Vec<Entry>) -> Vec<Block> {
    let numbering = Numbering::AsPrinted;
    let ordered = run.first().and_then(Entry::ordered);
    if let Some(ordered) = ordered.filter(|_| counts_from_one(&run)) {
        return vec![list_of(run, ordered, numbering)];
    }
    run.into_iter()
        .flat_map(|entry| entry.into_blocks(numbering, identity))
        .collect()
}

fn list_of(entries: Vec<Entry>, ordered: bool, numbering: Numbering) -> Block {
    let entries = entries.into_iter();
    Block::List {
        ordered,
        items: entries
            .map(|entry| entry.into_blocks(numbering, strip_marker))
            .collect(),
    }
}

/// Whether the numbers of `entries` are 1, 2, 3 and so on; bullets have
/// none to keep.
fn counts_from_one(entries: &[Entry]) -> bool {
    let numbers = entries
        .iter()
        .filter_map(|entry| entry.item.as_ref()?.number);
    numbers.zip(1..).all(|(number, count)| number == count)
}

/// The `items` at the shallowest indent, each with the deeper ones after it.
fn entries_of(items: Vec<Item>) -> Vec<Entry> {
    let base = items
        .iter()
        .map(|item| item.indent)
        .fold(f64::INFINITY, f64::min);
    let mut entries: Vec<Entry> = Vec::new();
    for item in items {
        let deeper = item.indent > base + INDENT_STEP;
        match entries.last_mut() {
            Some(last) if deeper => last.deeper.push(item),
            _ => entries.push(Entry::of(item, deeper)),
        }
    }
    entries
}

impl Entry {
    fn of(item: Item, deeper: bool) -> Self {
        let (item, deeper) = match deeper {
            true => (None, vec![item]),
            false => (Some(item), Vec::new()),
        };
        Entry { item, deeper }
    }

    /// Whether its item is numbered, if it has one.
    fn ordered(&self) -> Option<bool> {
        self.item.as_ref().map(|item| item.number.is_some())
    }

    /// The paragraph of its item, with its text as `written`, then what is
    /// nested in it.
    fn into_blocks(
        self,
        numbering: Numbering,
        written: fn(Vec<Piece>) -> Vec<Piece>,
    ) -> Vec<Block> {
        let item = self.item.map(|item| written(item.pieces));
        let mut blocks: Vec<Block> = item
            .map(|pieces| Block::Paragraph(inlines_of(pieces)))
            .into_iter()
            .collect();
        if !self.deeper.is_empty() {
            blocks.extend(listed(self.deeper, numbering));
        }
        blocks
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Block, Inline};
    use crate::readers::pdf::test_pdf::{Text, pdf, text};
    use crate::readers::pdf::{read_pdf, read_pdf_book};

    fn book(page: &[Text]) -> Vec<Block> {
        let bytes = pdf(&[page.to_vec()]);
        let book = read_pdf_book(&bytes, None, &mut |_, _| true).unwrap();
        book.model.blocks
    }

    /// One line per entry of `lines`, each at its `x`, top down.
    fn lines(lines: &[(&str, f64)]) -> Vec<Text> {
        let tops = (0..).map(|i| 700.0 - 14.0 * f64::from(i));
        lines
            .iter()
            .zip(tops)
            .map(|(&(line, x), y)| text(line, x, y))
            .collect()
    }

    fn para(text: &str) -> Block {
        Block::Paragraph(vec![Inline::Text(text.to_string())])
    }

    fn list(ordered: bool, items: &[&str]) -> Block {
        Block::List {
            ordered,
            items: items.iter().map(|item| vec![para(item)]).collect(),
        }
    }

    #[test]
    fn book_keeps_a_list_that_counts_from_one() {
        let page = lines(&[("1. Entregar.", 72.0), ("2. Assinar.", 72.0)]);

        assert_eq!(book(&page), [list(true, &["Entregar.", "Assinar."])]);
    }

    #[test]
    fn book_keeps_the_number_of_a_list_that_starts_later() {
        let page = lines(&[("5. Entregar.", 72.0), ("6. Assinar.", 72.0)]);

        assert_eq!(book(&page), [para("5. Entregar."), para("6. Assinar.")]);
    }

    #[test]
    fn book_keeps_the_numbers_of_a_list_interrupted_by_code() {
        let mut page = lines(&[("1. Instalar.", 72.0), ("2. Rodar:", 72.0)]);
        page.push(text("cargo run --release", 90.0, 660.0).mono());
        page.push(text("3. Conferir.", 72.0, 630.0));

        let code = Block::Code {
            language: None,
            text: "cargo run --release".to_string(),
        };
        assert_eq!(
            book(&page),
            [
                list(true, &["Instalar.", "Rodar:"]),
                code,
                para("3. Conferir.")
            ]
        );
    }

    #[test]
    fn book_keeps_numbers_that_skip() {
        let page = lines(&[("1. Entregar.", 72.0), ("3. Assinar.", 72.0)]);

        assert_eq!(book(&page), [para("1. Entregar."), para("3. Assinar.")]);
    }

    #[test]
    fn book_keeps_the_number_as_printed() {
        let page = lines(&[("2) Entregar.", 72.0), ("07. Assinar.", 72.0)]);

        assert_eq!(book(&page), [para("2) Entregar."), para("07. Assinar.")]);
    }

    #[test]
    fn book_splits_a_list_where_bullets_turn_into_numbers() {
        let page = lines(&[
            ("• Prazo.", 72.0),
            ("1. Entregar.", 72.0),
            ("2. Assinar.", 72.0),
        ]);

        let numbered = list(true, &["Entregar.", "Assinar."]);
        assert_eq!(book(&page), [list(false, &["Prazo."]), numbered]);
    }

    #[test]
    fn nested_list_keeps_its_own_numbers() {
        let page = lines(&[
            ("1. Entregar.", 72.0),
            ("4. Conferir.", 90.0),
            ("2. Assinar.", 72.0),
        ]);

        let outer = Block::List {
            ordered: true,
            items: vec![
                vec![para("Entregar."), para("4. Conferir.")],
                vec![para("Assinar.")],
            ],
        };
        assert_eq!(book(&page), [outer]);
    }

    #[test]
    fn item_with_a_nested_list_keeps_it_when_its_number_is_printed() {
        let page = lines(&[
            ("5. Entregar.", 72.0),
            ("• Cedo.", 90.0),
            ("6. Assinar.", 72.0),
        ]);

        let nested = list(false, &["Cedo."]);
        assert_eq!(
            book(&page),
            [para("5. Entregar."), nested, para("6. Assinar.")]
        );
    }

    #[test]
    fn read_pdf_still_drops_the_numbers_of_a_list() {
        let page = lines(&[("5. Entregar.", 72.0), ("• Assinar.", 72.0)]);

        let model = read_pdf(&pdf(&[page]), None).unwrap();

        assert_eq!(model.blocks, [list(true, &["Entregar.", "Assinar."])]);
    }

    #[test]
    fn book_keeps_deeper_items_before_a_numbered_list_out_of_it() {
        let page = lines(&[
            ("• To evaluate:", 90.0),
            ("1. Evaluate.", 72.0),
            ("2. Apply.", 72.0),
        ]);

        let numbered = list(true, &["Evaluate.", "Apply."]);
        assert_eq!(book(&page), [list(false, &["To evaluate:"]), numbered]);
    }
}
