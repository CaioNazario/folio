//! The metadata of an EPUB (spec 14, "Metadados"), read from its OPF
//! without opening the chapters.

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;

use serde_json::{Map, Value};

use super::layout::Layout;
use super::package::{Opf, opf_path, package_part, read_opf};
use crate::model::Metadata;
use crate::readers::{Element, Package, ReadError};

/// The `extra` key with the number of chapters.
pub const CHAPTERS_KEY: &str = "chapters";

/// The metadata of the EPUB `bytes`.
pub fn read_epub_metadata(bytes: &[u8]) -> Result<Metadata, ReadError> {
    let mut package = Package::open(bytes)?;
    let path = opf_path(&mut package)?;
    // The tree is dropped here, before `read_opf` builds it again.
    let found = package_part(&mut package, &path)?
        .child("metadata")
        .map(metadata_of);
    let mut found = found.unwrap_or_default();
    let book = read_opf(&mut package, &path)?;
    found
        .extra
        .insert(CHAPTERS_KEY.into(), book.chapters.len().into());
    found
        .extra
        .insert("layout".into(), layout_name(&book).into());
    Ok(found)
}

/// `reflowable`, `fixed` or `mixed`, by the layouts of the chapters.
fn layout_name(book: &Opf) -> &'static str {
    let fixed = book
        .chapters
        .iter()
        .filter(|c| c.layout == Layout::Fixed)
        .count();
    match fixed {
        0 => "reflowable",
        n if n == book.chapters.len() => "fixed",
        _ => "mixed",
    }
}

fn metadata_of(metadata: &Element) -> Metadata {
    let texts = |name: &str| texts_of(metadata, name);
    let authors = texts("creator");
    let date = texts("date").into_iter().next();
    let created_at = date.as_deref().and_then(publication_millis);
    let mut extra = extra_of(metadata);
    let unreadable = date.filter(|_| created_at.is_none());
    extra.extend(unreadable.map(|d| ("date".to_string(), d.into())));
    Metadata {
        title: title_of(metadata),
        author: (!authors.is_empty()).then(|| authors.join(", ")),
        keywords: texts("subject"),
        created_at,
        modified_at: modified(metadata).and_then(|m| publication_millis(&m)),
        extra,
        ..Metadata::default()
    }
}

/// The `dc:title` refined with `title-type` `main` (EPUB 3), or else the
/// first one.
fn title_of(metadata: &Element) -> Option<String> {
    let metas = metadata.descendants("meta");
    let main = metas.into_iter().find(|m| is_main_title_type(m));
    let id = main.and_then(|m| m.attribute("refines")?.strip_prefix('#'));
    let titles = metadata.descendants("title");
    let refined = id.and_then(|id| titles.into_iter().find(|t| t.attribute("id") == Some(id)));
    let title = refined.map(|t| t.text().trim().to_string());
    let first = || texts_of(metadata, "title").into_iter().next();
    title.filter(|t| !t.is_empty()).or_else(first)
}

fn is_main_title_type(meta: &Element) -> bool {
    meta.attribute("property") == Some("title-type") && meta.text().trim() == "main"
}

/// The trimmed texts of the elements `name`, the blank ones left out.
fn texts_of(metadata: &Element, name: &str) -> Vec<String> {
    let texts = metadata
        .descendants(name)
        .into_iter()
        .map(|e| e.text().trim().to_string());
    texts.filter(|t| !t.is_empty()).collect()
}

/// The publisher, the language and the description without markup.
fn extra_of(metadata: &Element) -> Map<String, Value> {
    let first = |name: &str| texts_of(metadata, name).into_iter().next();
    let fields = [
        ("publisher", first("publisher")),
        ("language", first("language")),
        (
            "description",
            first("description").map(|d| without_markup(&d)),
        ),
    ];
    let present = fields
        .into_iter()
        .filter_map(|(key, value)| Some((key.to_string(), value?.into())));
    present.collect()
}

/// `text` without its HTML tags, its spaces joined.
fn without_markup(text: &str) -> String {
    let mut plain = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => plain.push(c),
            _ => {}
        }
    }
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The `dcterms:modified` of the OPF metadata.
fn modified(metadata: &Element) -> Option<String> {
    let metas = metadata.descendants("meta");
    let meta = metas
        .into_iter()
        .find(|m| m.attribute("property") == Some("dcterms:modified"))?;
    Some(meta.text().trim().to_string())
}

/// A publication date in ms UTC: `YYYY`, `YYYY-MM` or `YYYY-MM-DD` at
/// midnight UTC, or an RFC 3339 instant.
fn publication_millis(text: &str) -> Option<i64> {
    if let Ok(instant) = text.parse::<Timestamp>() {
        return Some(instant.as_millisecond());
    }
    let mut parts = text.split('-').map(|p| p.parse::<i16>().ok());
    let year = parts.next()??;
    let month = parts.next().unwrap_or(Some(1))?;
    let day = parts.next().unwrap_or(Some(1))?;
    let date = Date::new(year, i8::try_from(month).ok()?, i8::try_from(day).ok()?).ok()?;
    let midnight = TimeZone::UTC
        .to_timestamp(date.to_datetime(jiff::civil::Time::midnight()))
        .ok()?;
    Some(midnight.as_millisecond())
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use crate::documents::test_docs::write_doc;
    use crate::epub::test_books::{Book, epub, xhtml};
    use crate::model::Metadata;
    use crate::workspace::test_env::TestEnv;

    /// The metadata of a book with `metadata` in its OPF, and how many rows
    /// of `document_metadata` keep it.
    fn metadata_of(metadata: &str) -> (Metadata, i64) {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let chapters = vec![
            xhtml("um.xhtml", "Um", "<p>a</p>"),
            xhtml("dois.xhtml", "Dois", "<p>b</p>"),
        ];
        let bytes = epub(&Book {
            chapters,
            metadata,
            ..Book::default()
        });
        let path = write_doc(&workspace, "Livro.epub", &bytes);
        let id: Uuid = workspace.index_file(&path).unwrap().unwrap().id;
        let found = workspace.document_metadata(id).unwrap().unwrap();
        let sql = "SELECT COUNT(*) FROM document_metadata WHERE document_id = ?1";
        let rows = workspace
            .conn()
            .query_row(sql, [id.to_string()], |row| row.get(0));
        (found, rows.unwrap())
    }

    #[test]
    fn epub_metadata_comes_from_the_opf() {
        let (metadata, cached) = metadata_of(
            "<dc:title>Dom Casmurro</dc:title><dc:creator>Machado de Assis</dc:creator>\
             <dc:creator>Editor</dc:creator><dc:subject>Romance</dc:subject>\
             <dc:subject>Brasil</dc:subject><dc:date>2026-03-18</dc:date>\
             <meta property=\"dcterms:modified\">2026-03-19T08:00:00Z</meta>",
        );

        assert_eq!(cached, 1);
        assert_eq!(metadata.title.as_deref(), Some("Dom Casmurro"));
        assert_eq!(metadata.author.as_deref(), Some("Machado de Assis, Editor"));
        assert_eq!(metadata.keywords, ["Romance", "Brasil"]);
        assert_eq!(metadata.created_at, Some(1_773_792_000_000));
        assert_eq!(metadata.modified_at, Some(1_773_907_200_000));
    }

    #[test]
    fn epub_metadata_extra_has_publisher_language_description_chapters_and_layout() {
        let (metadata, _) = metadata_of(
            "<dc:publisher>Garnier</dc:publisher><dc:language>pt-BR</dc:language>\
             <dc:description>&lt;p&gt;Um &lt;b&gt;clássico&lt;/b&gt;.&lt;/p&gt;</dc:description>\
             <dc:date>no tempo do rei</dc:date>",
        );

        let extra = &metadata.extra;
        assert_eq!(extra["publisher"], "Garnier");
        assert_eq!(extra["language"], "pt-BR");
        assert_eq!(extra["description"], "Um clássico.");
        assert_eq!(extra["chapters"], 2);
        assert_eq!(extra["layout"], "reflowable");
        assert_eq!(extra["date"], "no tempo do rei");
        assert_eq!(metadata.created_at, None);
    }

    #[test]
    fn epub3_title_is_the_one_refined_as_main() {
        let (metadata, _) = metadata_of(
            "<dc:title id=\"t1\">Coleção Clássicos</dc:title>\
             <dc:title id=\"t2\">Dom Casmurro</dc:title>\
             <meta refines=\"#t1\" property=\"title-type\">collection</meta>\
             <meta refines=\"#t2\" property=\"title-type\">main</meta>",
        );

        assert_eq!(metadata.title.as_deref(), Some("Dom Casmurro"));
    }
}
