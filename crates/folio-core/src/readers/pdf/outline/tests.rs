use super::OutlineEntry;
use crate::readers::pdf::test_pdf::{Writer, content, pdf, text};
use crate::readers::pdf::{glyphs_of, read_pdf_book};

/// The pages of [`outlined`]; its extra objects are numbered from 14.
const PAGES: [&str; 2] = ["10 0 R", "12 0 R"];

/// A two-page PDF with the `catalog` entries and the `extras` objects.
fn outlined(catalog: &str, extras: &[String]) -> Vec<u8> {
    let mut writer = Writer::default();
    writer.document(&[Vec::new(), Vec::new()], "", "<< >>");
    for extra in extras {
        writer.add(extra.as_str());
    }
    let catalog = format!("<< /Type /Catalog /Pages 2 0 R {catalog} >>");
    writer.objects[0] = catalog.into_bytes();
    writer.finish()
}

/// [`outlined`] with `/Outlines` as object 14 and `items` from 15.
fn bookmarked(items: &[String]) -> Vec<u8> {
    let root = "<< /Type /Outlines /First 15 0 R >>".to_string();
    let extras: Vec<String> = [root].into_iter().chain(items.to_vec()).collect();
    outlined("/Outlines 14 0 R", &extras)
}

fn item(title: &str, entries: &str) -> String {
    format!("<< /Title ({title}) {entries} >>")
}

fn levels(bytes: &[u8]) -> Vec<(String, u8)> {
    let entries = outline_of(bytes).into_iter();
    entries.map(|entry| (entry.title, entry.level)).collect()
}

fn outline_of(bytes: &[u8]) -> Vec<OutlineEntry> {
    read_pdf_book(bytes, None, &mut |_, _| true)
        .unwrap()
        .outline
}

#[test]
fn pdf_without_outline_has_no_entries() {
    let bytes = pdf(&[vec![text("Ata", 72.0, 700.0)]]);

    assert_eq!(outline_of(&bytes), []);
}

#[test]
fn outline_entries_come_in_reading_order_with_their_levels() {
    let bytes = bookmarked(&[
        item("One", "/First 16 0 R /Next 17 0 R"),
        item("One.One", ""),
        item("Two", ""),
    ]);

    let expected = [("One", 1), ("One.One", 2), ("Two", 1)];
    let expected = expected.map(|(title, level)| (title.to_string(), level));
    assert_eq!(levels(&bytes), expected);
}

fn pages(bytes: &[u8]) -> Vec<Option<usize>> {
    outline_of(bytes).iter().map(|entry| entry.page).collect()
}

#[test]
fn outline_entry_points_to_the_page_of_its_destination() {
    let by_reference = format!("/Dest [{} /Fit] /Next 16 0 R", PAGES[1]);
    let bytes = bookmarked(&[
        item("Second", &by_reference),
        item("First", "/Dest [0 /Fit]"),
    ]);

    assert_eq!(pages(&bytes), [Some(1), Some(0)]);
}

#[test]
fn outline_entry_follows_a_go_to_action() {
    let action = format!("/A << /S /GoTo /D [{} /Fit] >>", PAGES[1]);
    let bytes = bookmarked(&[item("Second", &action)]);

    assert_eq!(pages(&bytes), [Some(1)]);
}

/// A catalog whose name tree, under `/Kids`, names the second page `b`
/// and the first one `a`.
fn name_tree() -> (String, Vec<String>) {
    let catalog = "/Names << /Dests << /Kids [17 0 R] >> >>".to_string();
    let leaf = format!(
        "<< /Names [(a) [{} /Fit] (b) [{} /Fit]] >>",
        PAGES[0], PAGES[1]
    );
    (catalog, vec![leaf])
}

#[test]
fn outline_entry_finds_a_named_destination_in_the_name_tree() {
    let (names, nodes) = name_tree();
    let root = "<< /Type /Outlines /First 15 0 R >>".to_string();
    let items = [
        item("B", "/Dest (b) /Next 16 0 R"),
        item("A", "/A << /S /GoTo /D /a >>"),
    ];
    let extras: Vec<String> = [root].into_iter().chain(items).chain(nodes).collect();
    let bytes = outlined(&format!("/Outlines 14 0 R {names}"), &extras);

    assert_eq!(pages(&bytes), [Some(1), Some(0)]);
}

#[test]
fn outline_entry_finds_a_named_destination_in_the_catalog_dictionary() {
    let dests = format!("/Dests << /a [{} /Fit] /b [{} /Fit] >>", PAGES[0], PAGES[1]);
    let root = "<< /Type /Outlines /First 15 0 R >>".to_string();
    let items = [item("B", "/Dest /b /Next 16 0 R"), item("A", "/Dest (a)")];
    let extras: Vec<String> = [root].into_iter().chain(items).collect();
    let bytes = outlined(&format!("/Outlines 14 0 R {dests}"), &extras);

    assert_eq!(pages(&bytes), [Some(1), Some(0)]);
}

#[test]
fn outline_destination_can_be_a_dictionary() {
    let dests = format!("/Dests << /a << /D [{} /Fit] >> /b 17 0 R >>", PAGES[0]);
    let root = "<< /Type /Outlines /First 15 0 R >>".to_string();
    let extras = [
        root,
        item("A", "/Dest /a /Next 16 0 R"),
        item("B", "/Dest /b"),
        format!("<< /D [{} /Fit] >>", PAGES[1]),
    ];
    let bytes = outlined(&format!("/Outlines 14 0 R {dests}"), &extras);

    assert_eq!(pages(&bytes), [Some(0), Some(1)]);
}

fn tops(bytes: &[u8]) -> Vec<Option<f64>> {
    outline_of(bytes).iter().map(|entry| entry.top).collect()
}

/// One top-level bookmark for each of `entries`.
fn siblings(entries: &[impl AsRef<str>]) -> Vec<String> {
    let sibling = |(index, entry): (usize, &_)| {
        let next = (index + 1 < entries.len()).then(|| format!("/Next {} 0 R", 16 + index));
        let entry: &str = AsRef::as_ref(entry);
        item("Here", &format!("{entry} {}", next.unwrap_or_default()))
    };
    entries.iter().enumerate().map(sibling).collect()
}

/// One bookmark per destination, each on the first page.
fn pointing(destinations: &[&str]) -> Vec<String> {
    let on_first = |view: &&str| format!("/Dest [{} {view}]", PAGES[0]);
    siblings(&destinations.iter().map(on_first).collect::<Vec<_>>())
}

#[test]
fn outline_entry_knows_the_height_of_its_destination() {
    let bytes = bookmarked(&pointing(&[
        "/XYZ 72 700 0",
        "/FitH 700",
        "/FitBH 700",
        "/XYZ 72 null 0",
        "/Fit",
        "/FitV 72",
    ]));

    let top = Some(792.0 - 700.0);
    assert_eq!(tops(&bytes), [top, top, top, None, None, None]);
}

/// A PDF whose first page has the `entries`, a word at (72, 700) and one
/// bookmark for each of `destinations`.
fn visible_page(entries: &str, destinations: &[&str]) -> Vec<u8> {
    let mut writer = Writer::default();
    let word = content(&[text("Here", 72.0, 700.0)]);
    writer.document(&[word, Vec::new()], "", "<< >>");
    writer.add("<< /Type /Outlines /First 15 0 R >>");
    for bookmark in pointing(destinations) {
        writer.add(bookmark);
    }
    writer.objects[0] = b"<< /Type /Catalog /Pages 2 0 R /Outlines 14 0 R >>".to_vec();
    let page = String::from_utf8(writer.objects[9].clone()).unwrap();
    let page = page.replacen("<<", &format!("<< {entries}"), 1);
    writer.objects[9] = page.into_bytes();
    writer.finish()
}

#[test]
fn outline_height_follows_the_visible_page() {
    let cropped = visible_page("/CropBox [20 30 500 750]", &["/XYZ 72 700 0"]);
    // Turned a quarter, the height on the page comes from `left`.
    let turned = visible_page("/Rotate 90", &["/XYZ 72 700 0", "/FitH 700"]);

    assert_eq!(tops(&cropped), [Some(glyphs_of(&cropped)[0].y)]);
    assert_eq!(tops(&turned), [Some(glyphs_of(&turned)[0].y), None]);
}

#[test]
fn outline_entry_with_a_broken_destination_has_no_page() {
    let broken = [
        "",
        "/Dest /nowhere",
        "/Dest [99 0 R /Fit]",
        "/Dest [2 /Fit]",
        "/Dest [-1 /Fit]",
        "/Dest []",
        "/Dest 7",
        "/A << /S /URI /URI (https://example.com) >>",
        "/A << /S /GoToR /F (other.pdf) /D [0 /Fit] >>",
    ];
    let bytes = bookmarked(&siblings(&broken));

    assert_eq!(pages(&bytes), vec![None; broken.len()]);
}

#[test]
fn outline_title_is_one_line_of_text() {
    // "  Introdução \n  geral " in UTF-16BE, after its byte order mark.
    let utf16: String = "\u{feff}  Introdução \r\n\t geral "
        .encode_utf16()
        .map(|unit| format!("{unit:04X}"))
        .collect();
    let bytes = bookmarked(&[format!("<< /Title <{utf16}> >>")]);

    assert_eq!(levels(&bytes), [("Introdução geral".to_string(), 1)]);
}

#[test]
fn blank_outline_entry_leaves_its_children_a_level_up() {
    let bytes = bookmarked(&[
        item("  ", "/First 16 0 R /Next 17 0 R"),
        item("Child", ""),
        item("Two", ""),
    ]);

    let expected = [("Child", 1), ("Two", 1)];
    let expected = expected.map(|(title, level)| (title.to_string(), level));
    assert_eq!(levels(&bytes), expected);
}

#[test]
fn outline_that_loops_ends() {
    let next = bookmarked(&[item("A", "/Next 16 0 R"), item("B", "/Next 15 0 R")]);
    let first = bookmarked(&[item("A", "/First 15 0 R")]);
    let root = "<< /Type /Outlines /First 15 0 R >>".to_string();
    let extras = [
        root,
        item("A", "/Dest (a)"),
        "<< /Kids [16 0 R 17 0 R] >>".to_string(),
        format!("<< /Names [(a) [{} /Fit]] >>", PAGES[1]),
    ];
    let names = "/Names << /Dests << /Kids [16 0 R] >> >>";
    let kids = outlined(&format!("/Outlines 14 0 R {names}"), &extras);

    let titles = |bytes: &[u8]| levels(bytes).into_iter().map(|(title, _)| title);
    assert_eq!(titles(&next).collect::<Vec<_>>(), ["A", "B"]);
    assert_eq!(titles(&first).collect::<Vec<_>>(), ["A"]);
    assert_eq!(pages(&kids), [Some(1)]);
}

/// `count` entries, each linked to the following one by `link`.
fn chain(count: usize, link: &str) -> Vec<String> {
    let entry = |index| match index + 1 < count {
        true => item("Here", &format!("/{link} {} 0 R", 16 + index)),
        false => item("Here", ""),
    };
    (0..count).map(entry).collect()
}

/// A bookmark to each of `names`, resolved in a tree of 100 001 names.
fn crowded(names: [usize; 2]) -> Vec<u8> {
    let root = "<< /Type /Outlines /First 15 0 R >>".to_string();
    let entries = [
        item("A", &format!("/Dest (n{}) /Next 16 0 R", names[0])),
        item("B", &format!("/Dest (n{})", names[1])),
    ];
    let pairs: String = (1..=100_001)
        .map(|number| format!("(n{number}) [0 /Fit] "))
        .collect();
    let leaf = format!("<< /Names [{pairs}] >>");
    let extras: Vec<String> = [root].into_iter().chain(entries).chain([leaf]).collect();
    let names = "/Names << /Dests 17 0 R >>";
    outlined(&format!("/Outlines 14 0 R {names}"), &extras)
}

#[test]
fn outline_stops_at_its_limits() {
    let long = bookmarked(&chain(10_001, "Next"));
    let deep = bookmarked(&chain(40, "First"));
    let wordy = bookmarked(&[item(&"é".repeat(1_500), "")]);
    let named = crowded([100_000, 100_001]);

    assert_eq!(outline_of(&long).len(), 10_000);
    assert_eq!(outline_of(&deep).len(), 32);
    assert_eq!(outline_of(&wordy)[0].title.chars().count(), 1_000);
    assert_eq!(pages(&named), [Some(0), None]);
}
