//! Conversion: a reader, the document model, then a writer, published as a
//! new file next to the original (spec 08, "Fluxo").

mod control;
mod md_assets;
mod queue;
mod read;
mod write;

use std::ffi::OsString;
use std::path::Path;

use uuid::Uuid;

use crate::display::ImageResolver;
use crate::documents::{Document, Format};
use crate::model::DocumentModel;
use crate::paths::RelativePath;
use crate::size_limit::{MAX_DOCUMENT_BYTES, read_capped};
use crate::workspace::Workspace;
use crate::{Error, Result};
pub use control::{Control, Progress, Stage};
pub use queue::{ConversionEvent, ConversionQueue, Emitter, Job, Runner};
use read::read_model;
use write::publish_derivative;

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
        let (original, model) = self.model_of(id, target, password, control)?;
        control.report(Stage::Writing, None);
        let published = self.publish(&original, target, &model, control)?;
        let path = RelativePath::from_absolute(self.root(), &published)?;
        // The name keeps the original's stem, so it is always a document.
        let derivative = self.index_file(&path)?.expect("a derivative is a document");
        // The link keeps both files' mtimes as they are now (spec 04).
        let original = self.index_file(&original.path)?.unwrap_or(original);
        self.record_conversion(&original, &derivative);
        Ok(derivative)
    }

    /// The original `id` and its model. The original's bytes are freed
    /// here, before the derivative is written: a large PDF would otherwise
    /// stay in memory next to the model and the writer's output.
    fn model_of(
        &self,
        id: Uuid,
        target: Format,
        password: Option<&str>,
        control: &Control,
    ) -> Result<(Document, DocumentModel)> {
        let (original, bytes) = self.read_original(id, target, MAX_DOCUMENT_BYTES)?;
        control.report(Stage::Reading, None);
        let mut images = ImageResolver::new(self, &original.path);
        let model = read_model(original.format, &bytes, password, control, &mut |url| {
            images.lookup(url)
        })
        .map_err(|e| Error::read(id, e))?;
        drop(images);
        Ok((original, model))
    }

    /// The original `id` and its bytes, once it is known to convert to
    /// `target`.
    fn read_original(&self, id: Uuid, target: Format, limit: u64) -> Result<(Document, Vec<u8>)> {
        let (original, file, full) = self.open_valid(id)?;
        let convertible = [original.format, target].map(|f| Format::CONVERTIBLE.contains(&f));
        if original.format == target || convertible.contains(&false) {
            return Err(Error::ConversionUnavailable(id, target));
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
    name.with_extension(target.as_str()).into_os_string()
}

#[cfg(test)]
mod tests;
