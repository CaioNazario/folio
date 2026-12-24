//! What each page of a PDF is called: the `/PageLabels` of its catalog.

use std::collections::BTreeMap;

use hayro_interpret::hayro_syntax::Pdf;
use hayro_interpret::hayro_syntax::object::{
    Array, Dict, MaybeRef, Name, Object, String as PdfString,
};
use hayro_interpret::hayro_syntax::xref::XRef;

use super::outline::links::Links;
use super::outline::names::as_dict;
use super::text_string;

/// The highest number written in roman; past it, in decimal.
const MAX_ROMAN: u64 = 3999;
/// The most times a letter repeats; past it, the number is in decimal.
const MAX_LETTERS: u64 = 10;
const MAX_PREFIX: usize = 100;

/// How the pages from one index on are numbered.
struct Range {
    prefix: String,
    style: Option<u8>,
    start: u64,
}

/// The ranges by the index of their first page.
type Ranges = BTreeMap<usize, Range>;

/// The label of each page of `pdf`.
pub fn labels_of(pdf: &Pdf) -> Vec<String> {
    let ranges = ranges_of(pdf);
    let pages = 0..pdf.pages().len();
    pages.map(|page| label_of(page, &ranges)).collect()
}

/// Whether the catalog of `pdf` says what its pages are called.
pub fn declares_labels(pdf: &Pdf) -> bool {
    !ranges_of(pdf).is_empty()
}

/// The label of `page`, or its position when the ranges give it none.
fn label_of(page: usize, ranges: &Ranges) -> String {
    let range = ranges.range(..=page).next_back();
    let label = range.map(|(first, range)| range.label((page - first) as u64));
    let label = label.filter(|label| !label.is_empty());
    label.unwrap_or_else(|| (page + 1).to_string())
}

impl Range {
    /// The label of the page `offset` pages after the first of the range.
    fn label(&self, offset: u64) -> String {
        format!("{}{}", self.prefix, self.numeral(self.start + offset))
    }

    /// `number` in the style of the range; nothing when it has none.
    fn numeral(&self, number: u64) -> String {
        match self.style {
            Some(b'R') if number <= MAX_ROMAN => roman(number).to_ascii_uppercase(),
            Some(b'r') if number <= MAX_ROMAN => roman(number),
            Some(b'A') if number <= MAX_LETTERS * 26 => letters(number).to_ascii_uppercase(),
            Some(b'a') if number <= MAX_LETTERS * 26 => letters(number),
            Some(b'D' | b'R' | b'r' | b'A' | b'a') => number.to_string(),
            _ => String::new(),
        }
    }
}

const ROMAN_DIGITS: [(u64, &str); 13] = [
    (1000, "m"),
    (900, "cm"),
    (500, "d"),
    (400, "cd"),
    (100, "c"),
    (90, "xc"),
    (50, "l"),
    (40, "xl"),
    (10, "x"),
    (9, "ix"),
    (5, "v"),
    (4, "iv"),
    (1, "i"),
];

fn roman(mut number: u64) -> String {
    let mut out = String::new();
    for (value, digit) in ROMAN_DIGITS {
        out.push_str(&digit.repeat((number / value) as usize));
        number %= value;
    }
    out
}

/// `a` to `z`, then `aa` to `zz`, and so on.
fn letters(number: u64) -> String {
    let index = number - 1;
    let letter = char::from(b'a' + (index % 26) as u8);
    let times = (index / 26) as usize + 1;
    std::iter::repeat_n(letter, times).collect()
}

fn ranges_of(pdf: &Pdf) -> Ranges {
    let mut ranges = Ranges::new();
    let catalog = pdf.xref().get::<Dict<'_>>(pdf.xref().root_id());
    let tree = catalog.and_then(|catalog| catalog.get::<Dict<'_>>(b"PageLabels"));
    let pages = pdf.pages().len();
    let mut pending: Vec<Dict<'_>> = tree.into_iter().collect();
    let mut links = Links::new(pdf.xref());
    while let Some(node) = pending.pop() {
        add_ranges(&node, pdf.xref(), pages, &mut ranges);
        pending.extend(kids_of(&node, &mut links));
    }
    ranges
}

fn kids_of<'a>(node: &Dict<'a>, links: &mut Links<'a>) -> Vec<Dict<'a>> {
    let kids = node.get::<Array<'a>>(b"Kids");
    let kids = kids.iter().flat_map(|kids| kids.raw_iter());
    let followed = kids.filter_map(|kid| as_dict(kid).and_then(|kid| links.follow(kid)));
    followed.collect()
}

/// The `/Nums` of a node: each page index followed by its range.
fn add_ranges<'a>(node: &Dict<'a>, xref: &'a XRef, pages: usize, ranges: &mut Ranges) {
    let Some(pairs) = node.get::<Array<'a>>(b"Nums") else {
        return;
    };
    let mut items = pairs.raw_iter();
    while let (Some(index), Some(value)) = (items.next(), items.next()) {
        let MaybeRef::NotRef(Object::Number(index)) = index else {
            continue;
        };
        let Ok(index) = usize::try_from(index.as_i64()) else {
            continue;
        };
        if index >= pages {
            continue;
        }
        if let Some(dict) = dict_of(value, xref) {
            ranges.insert(index, range_of(&dict));
        }
    }
}

fn dict_of<'a>(value: MaybeRef<Object<'a>>, xref: &'a XRef) -> Option<Dict<'a>> {
    match value {
        MaybeRef::Ref(reference) => xref.get::<Dict<'a>>(reference.into()),
        MaybeRef::NotRef(value) => value.into_dict(),
    }
}

fn range_of(dict: &Dict<'_>) -> Range {
    let style = dict.get::<Name<'_>>(b"S");
    Range {
        prefix: prefix_of(dict),
        style: style.and_then(|name| name.first().copied()),
        start: start_of(dict),
    }
}

/// `/P` on one line, cut at `MAX_PREFIX` characters.
fn prefix_of(dict: &Dict<'_>) -> String {
    let Some(prefix) = dict.get::<PdfString<'_>>(b"P") else {
        return String::new();
    };
    let decoded = text_string::decode(&prefix);
    let line = decoded.chars().filter(|c| !c.is_control());
    line.take(MAX_PREFIX).collect()
}

/// `/St`, 1 when it is missing or lower.
fn start_of(dict: &Dict<'_>) -> u64 {
    let start = dict.get::<i64>(b"St").unwrap_or(1);
    u64::try_from(start).unwrap_or(1).max(1)
}

#[cfg(test)]
mod tests {
    use crate::readers::pdf::read_pdf_book;
    use crate::readers::pdf::test_pdf::{Writer, content, text};

    /// The labels of a PDF of `pages` pages whose catalog has `entries`,
    /// with `object`, when there is one, numbered where `entries` says `$id`.
    fn labels_with(pages: usize, entries: &str, object: Option<&str>) -> Vec<String> {
        let page = content(&[text("Texto", 72.0, 700.0)]);
        let mut writer = Writer::default();
        writer.document(&vec![page; pages], "", "<< >>");
        let id = writer.objects.len() + 1;
        if let Some(object) = object {
            writer.add(object.replace("$self", &id.to_string()));
        }
        let entries = entries.replace("$id", &id.to_string());
        let catalog = format!("<< /Type /Catalog /Pages 2 0 R {entries} >>");
        writer.objects[0] = catalog.into_bytes();
        let book = read_pdf_book(&writer.finish(), None, &mut |_, _| true).unwrap();
        book.labels
    }

    #[test]
    fn pdf_without_page_labels_numbers_its_pages() {
        assert_eq!(labels_with(3, "", None), ["1", "2", "3"]);
    }

    #[test]
    fn page_labels_follow_their_ranges() {
        let ranges = "/PageLabels << /Nums [0 << /S /r >> 2 << /S /D /St 7 >>] >>";

        assert_eq!(labels_with(4, ranges, None), ["i", "ii", "7", "8"]);
    }

    #[test]
    fn page_labels_have_every_style() {
        let ranges = "/PageLabels << /Nums [0 << /S /D >> 1 << /S /R /St 4 >> \
                      2 << /S /r /St 1949 >> 3 << /S /A /St 26 >> 5 << /S /a /St 53 >>] >>";

        let labels = labels_with(6, ranges, None);

        assert_eq!(labels, ["1", "IV", "mcmxlix", "Z", "AA", "aaa"]);
    }

    #[test]
    fn page_labels_carry_their_prefix() {
        let ranges = "/PageLabels << /Nums [0 << /P (Capa) >> 1 << /S /D /P (A-) >>] >>";

        assert_eq!(labels_with(3, ranges, None), ["Capa", "A-1", "A-2"]);
    }

    #[test]
    fn page_labels_in_nested_nodes_are_read() {
        // The first kid is a node with a leaf of its own, written inline.
        let ranges = "/PageLabels << /Kids [$id 0 R << /Nums [2 << /S /D >>] >>] >>";
        let node = "<< /Kids [<< /Nums [0 << /S /r >>] >>] >>";

        let labels = labels_with(3, ranges, Some(node));

        assert_eq!(labels, ["i", "ii", "1"]);
    }

    #[test]
    fn pages_before_the_first_range_have_their_position() {
        let ranges = "/PageLabels << /Nums [2 << /S /r >> 3 << >>] >>";

        assert_eq!(labels_with(4, ranges, None), ["1", "2", "i", "4"]);
    }

    #[test]
    fn hostile_page_labels_stay_within_limits() {
        // The first kid lists itself; the ranges past the last page are dropped.
        let ranges = "/PageLabels << /Kids [$id 0 R] >>";
        let node = format!(
            "<< /Kids [$self 0 R] /Nums [0 << /S /r /St 3999 >> 2 << /S /a /St 260 >> \
             4 << /P ({}) >> 5 << /P (A\\nB\\rC) >> 9 << /S /D >>] >>",
            "x".repeat(500)
        );

        let labels = labels_with(6, ranges, Some(&node));

        let (z, long) = ("z".repeat(10), "x".repeat(100));
        assert_eq!(labels, ["mmmcmxcix", "4000", &z, "261", &long, "ABC"]);
    }
}
