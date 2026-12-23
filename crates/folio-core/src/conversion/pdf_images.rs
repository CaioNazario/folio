//! PDF → PNG and PDF → JPG: one image per page, in a new folder (spec 08,
//! "PDF → JPG e PDF → PNG").

mod render;
#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::io::{self, BufWriter, Write};
use std::path::Path;

use hayro::RenderCache;
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use uuid::Uuid;

use super::folder::{FolderWriter, PublishedFolder, number};
use super::write::WriteFailure;
use super::{Control, Stage};
use crate::documents::{Document, Format};
use crate::images::ExifTexts;
use crate::readers::{ReadError, open_pdf_owned, pdf_metadata_of};
use crate::workspace::Workspace;
use crate::writers::{PageImage, write_page_jpeg, write_page_png};
use crate::{Error, Result};
pub(crate) use render::{Rendered, render_page};

impl Workspace {
    /// Publishes the pages of the PDF `bytes` as the `target` images of a
    /// folder next to `original`; all the pages or none. Each page is
    /// rendered, written and dropped before the next one.
    pub(super) fn publish_pdf_images(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        target: Format,
        password: Option<&str>,
        control: &Control,
    ) -> Result<PublishedFolder> {
        let id = original.id;
        let pdf = open_pdf_owned(bytes, password).map_err(|e| Error::read(id, e))?;
        let name = Path::new(original.path.file_name());
        let stem = name.file_stem().unwrap_or(name.as_os_str());
        control.report(Stage::Writing, Some(0.0));
        self.publish_folder_of(original, control, |writer| {
            write_pages(
                writer,
                &pdf,
                &Run {
                    stem,
                    target,
                    id,
                    control,
                },
            )
        })
    }
}

/// Renders and writes the pages of `pdf` one after the other, as the files
/// of `writer`.
fn write_pages(
    writer: &mut FolderWriter,
    pdf: &Pdf,
    run: &Run,
) -> std::result::Result<(), WriteFailure> {
    let pages = pdf.pages();
    if pages.is_empty() {
        return Err(WriteFailure::Writer("the PDF has no pages".to_string()));
    }
    let texts = texts_of(pdf);
    let settings = InterpreterSettings::default();
    for (index, page) in pages.iter().enumerate() {
        if run.control.is_cancelled() {
            return Err(WriteFailure::Cancelled);
        }
        let image = render_page(page, &RenderCache::new(), &settings, f64::INFINITY);
        write_page(writer, run, image, &texts, (index + 1, pages.len()))?;
        let done = (index + 1) as f64 / pages.len() as f64;
        run.control.report(Stage::Writing, Some(done));
    }
    Ok(())
}

/// What the pages of one conversion have in common.
struct Run<'a> {
    stem: &'a OsStr,
    target: Format,
    id: Uuid,
    control: &'a Control,
}

/// Writes the image of page `position` of `total`.
fn write_page(
    writer: &mut FolderWriter,
    run: &Run,
    image: Option<Rendered>,
    texts: &ExifTexts,
    (position, total): (usize, usize),
) -> std::result::Result<(), WriteFailure> {
    let Some(image) = image else {
        let reason = ReadError::Failed("a page has no area to render".to_string());
        return Err(WriteFailure::Publish(Error::read(run.id, reason)));
    };
    let file = file_name(run.stem, position, total, run.target);
    writer.add_with(&file, |out| write_image(out, &image, texts, run.target))
}

fn write_image(
    out: impl Write,
    image: &Rendered,
    texts: &ExifTexts,
    target: Format,
) -> io::Result<()> {
    let page = PageImage {
        rgb: &image.rgb,
        width: image.width,
        height: image.height,
        dpi: image.dpi,
        texts,
    };
    let mut out = BufWriter::new(out);
    let written = match target {
        Format::Jpeg => write_page_jpeg(&mut out, &page),
        _ => write_page_png(&mut out, &page),
    };
    written.map_err(|e| io::Error::other(format!("{e:?}")))?;
    out.flush()
}

/// The title, author and date of the PDF, as the images keep them.
fn texts_of(pdf: &Pdf) -> ExifTexts {
    let metadata = pdf_metadata_of(pdf);
    ExifTexts {
        title: metadata.title,
        author: metadata.author,
        created: creation_date(pdf),
    }
}

/// `Trabalho-01.png` for the first of the pages of `Trabalho.pdf`.
fn file_name(stem: &OsStr, position: usize, total: usize, target: Format) -> OsString {
    let mut name = stem.to_os_string();
    name.push(format!(
        "-{}.{}",
        number(position, total),
        target.extension()
    ));
    name
}

/// The creation date of the PDF as ISO 8601 without a zone: the numbers it
/// declares, in its own local time (the formats keep no zone).
fn creation_date(pdf: &Pdf) -> Option<String> {
    let t = pdf.metadata().creation_date?;
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        t.year, t.month, t.day, t.hour, t.minute, t.second
    ))
}
