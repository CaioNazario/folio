//! Conversion: a reader, the document model, then a writer, published as a
//! new file next to the original (spec 08, "Fluxo").

mod control;
mod epub;
mod folder;
mod image;
mod md_assets;
mod odt;
mod pdf_images;
mod queue;
mod read;
mod write;
mod xlsx_csv;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::display::{ImageResolver, refuse_protected_odt};
use crate::documents::{Document, Format};
use crate::model::DocumentModel;
use crate::paths::RelativePath;
use crate::size_limit::{MAX_DOCUMENT_BYTES, read_capped};
use crate::workspace::Workspace;
use crate::{Error, Result};
pub use control::{Control, Progress, Stage};
use folder::PublishedFolder;
pub use queue::{ConversionEvent, ConversionQueue, Emitter, Job, Runner};
use read::read_model;
use write::publish_derivative;

/// The result of a conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct Converted {
    /// The derivative, or the first file of the folder.
    pub document: Document,
    /// The folder that holds the files, when the output is one.
    pub folder: Option<RelativePath>,
}

/// What a conversion put in the workspace.
enum Published {
    File(PathBuf),
    Folder(PublishedFolder),
}

impl Workspace {
    /// Converts the document `id` to `target`, publishing the derivative in
    /// the original's directory, and returns it as indexed. `password`
    /// opens a protected original.
    pub fn convert(&self, id: Uuid, target: Format, password: Option<&str>) -> Result<Document> {
        self.convert_with(id, target, password, &Control::silent())
    }

    /// [`Workspace::convert`], reporting progress to `control` and stopping
    /// when it is cancelled.
    pub fn convert_with(
        &self,
        id: Uuid,
        target: Format,
        password: Option<&str>,
        control: &Control,
    ) -> Result<Document> {
        Ok(self.convert_output(id, target, password, control)?.document)
    }

    /// [`Workspace::convert_with`], keeping the folder when the output is
    /// one (spec 08, "Saída em pasta"). The document is the derivative, or
    /// the first file of the folder that is a document.
    pub fn convert_output(
        &self,
        id: Uuid,
        target: Format,
        password: Option<&str>,
        control: &Control,
    ) -> Result<Converted> {
        let (original, bytes) = self.read_original(id, target, MAX_DOCUMENT_BYTES)?;
        control.report(Stage::Reading, None);
        let published = self.written(&original, bytes, target, password, control)?;
        self.index_published(original, published)
    }

    /// Indexes what was published and records it as converted from
    /// `original`.
    fn index_published(&self, original: Document, published: Published) -> Result<Converted> {
        let (files, dir) = match published {
            Published::File(path) => (vec![path], None),
            Published::Folder(folder) => (folder.files, Some(folder.dir)),
        };
        let derivatives = self.index_all(&files, dir.is_none())?;
        let document = derivatives.first().cloned();
        let document = document.ok_or(Error::WriteFailed(original.id))?;
        // The link keeps both files' mtimes as they are now (spec 04).
        let original = self.index_file(&original.path)?.unwrap_or(original);
        for derivative in &derivatives {
            self.record_conversion(&original, derivative);
        }
        let folder = dir
            .map(|dir| RelativePath::from_absolute(self.root(), &dir))
            .transpose()?;
        Ok(Converted { document, folder })
    }

    /// The documents among the published `files`, indexed. A published
    /// folder is whole and visible: a file that does not index (`strict` is
    /// false) is skipped, and the watcher indexes it later; nothing the
    /// conversion made is deleted.
    fn index_all(&self, files: &[PathBuf], strict: bool) -> Result<Vec<Document>> {
        let mut documents = Vec::new();
        for file in files {
            let path = RelativePath::from_absolute(self.root(), file)?;
            match self.index_file(&path) {
                Ok(indexed) => documents.extend(indexed),
                Err(error) if strict => return Err(error),
                Err(error) => log::warn!("cannot index {}: {error}", file.display()),
            }
        }
        Ok(documents)
    }

    /// Converts the original's `bytes` and publishes the derivative. The
    /// bytes are freed before the derivative is written: a large PDF would
    /// otherwise stay in memory next to the model and the writer's output.
    fn written(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        target: Format,
        password: Option<&str>,
        control: &Control,
    ) -> Result<Published> {
        let file = |path: Result<PathBuf>| path.map(Published::File);
        match (original.format, target) {
            (Format::Odt, Format::Pdf) => {
                return file(self.publish_odt_pdf(original, bytes, control));
            }
            (Format::Jpeg | Format::Png, _) => {
                return file(self.publish_image(original, bytes, target, control));
            }
            (Format::Pdf, Format::Epub) => {
                return file(self.publish_pdf_epub(original, bytes, password, control));
            }
            (Format::Pdf, Format::Png | Format::Jpeg) | (Format::Xlsx, Format::Csv) => {
                return self.written_folder(original, bytes, target, password, control);
            }
            _ => {}
        }
        let model = self.model_of(original, bytes, password, control)?;
        control.report(Stage::Writing, None);
        file(self.publish(original, target, &model, control))
    }

    /// The folder of the pairs whose output is one.
    fn written_folder(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        target: Format,
        password: Option<&str>,
        control: &Control,
    ) -> Result<Published> {
        let folder = match target {
            Format::Csv => self.publish_xlsx_csv(original, bytes, password, control),
            _ => self.publish_pdf_images(original, bytes, target, password, control),
        };
        folder.map(Published::Folder)
    }

    /// The model of the original, read from its `bytes`.
    fn model_of(
        &self,
        original: &Document,
        bytes: Vec<u8>,
        password: Option<&str>,
        control: &Control,
    ) -> Result<DocumentModel> {
        let mut images = ImageResolver::new(self, &original.path);
        let model = read_model(original.format, &bytes, password, control, &mut |url| {
            images.lookup(url)
        })
        .map_err(|e| Error::read(original.id, e))?;
        Ok(model)
    }

    /// The original `id` and its bytes, once it is known to convert to
    /// `target`.
    fn read_original(&self, id: Uuid, target: Format, limit: u64) -> Result<(Document, Vec<u8>)> {
        let (original, file, full) = self.open_valid(id)?;
        if !original.format.conversion_targets().contains(&target) {
            return Err(Error::ConversionUnavailable(id, target));
        }
        if original.format == Format::Odt {
            refuse_protected_odt(&original)?;
        }
        let bytes = read_capped(file, &full, limit)?;
        Ok((original, bytes))
    }

    /// Writes `model` in `target` next to `original` (next to the link, for
    /// a symlink, spec 04) and returns the derivative's path.
    fn publish(
        &self,
        original: &Document,
        target: Format,
        model: &DocumentModel,
        control: &Control,
    ) -> Result<std::path::PathBuf> {
        let full = original.path.resolve(self.root());
        let dir = full.parent().unwrap_or(self.root());
        let name = derivative_name(original, target);
        publish_derivative(self.tmp_dir(), dir, &name, model, target, control)
            .map_err(|failure| failure.into_error(original.id))
    }
}

/// The original's name with the extension of `target`: `Trabalho.pdf` →
/// `Trabalho.docx`.
fn derivative_name(original: &Document, target: Format) -> OsString {
    let name = Path::new(original.path.file_name());
    name.with_extension(target.extension()).into_os_string()
}

#[cfg(test)]
pub(super) mod tests;
