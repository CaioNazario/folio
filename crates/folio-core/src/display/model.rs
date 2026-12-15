//! Any document model as safe HTML for the stage: the model printed by
//! comrak, as the MD, and sanitized the same way. The format that produced
//! the model is not known here.

use std::fs::File;
use std::path::Path;

use comrak::Arena;

use super::image_files::{DOCUMENT_IMAGES_LIMIT, IMAGE_LIMIT};
use super::markdown::{ImageOutcome, MarkdownContent, Unshown, render_tree};
use crate::model::DocumentModel;
use crate::readers::{ReadError, image_mime};
use crate::size_limit::read_capped;
use crate::writers::{MdImage, model_tree};
use crate::{DocumentRef, Error, Result};

/// The folder the tree points its images to; only a name to find them by.
const ASSETS: &str = "images";

/// The document in `file`, at `path`, read by `read` and shown as the
/// content of the stage; a file over `limit` bytes is not read.
pub(super) fn model_display(
    file: File,
    path: &Path,
    doc: DocumentRef,
    limit: u64,
    read: fn(&[u8]) -> std::result::Result<DocumentModel, ReadError>,
) -> Result<MarkdownContent> {
    let bytes = read_capped(file, path, limit)?;
    let model = read(&bytes).map_err(|e| Error::read_document(doc, e))?;
    Ok(MarkdownContent {
        html: model_html(&model),
        truncated: false,
    })
}

/// The HTML of the document `model`.
pub(super) fn model_html(model: &DocumentModel) -> String {
    let arena = Arena::new();
    let (root, images) = model_tree(&arena, &model.blocks, ASSETS);
    let mut images = Pictures::new(images);
    render_tree(root, &mut |url| images.outcome(url))
}

/// The pictures of the document, embedded within the limits of the
/// Markdown images (spec 07).
struct Pictures {
    images: Vec<MdImage>,
    embedded: u64,
}

impl Pictures {
    fn new(images: Vec<MdImage>) -> Self {
        Self {
            images,
            embedded: 0,
        }
    }

    /// What the picture at `url` becomes.
    fn outcome(&mut self, url: &str) -> ImageOutcome {
        self.embed(url)
            .unwrap_or_else(|reason| ImageOutcome::Placeholder { reason, link: None })
    }

    fn embed(&mut self, url: &str) -> std::result::Result<ImageOutcome, Unshown> {
        let name = url.strip_prefix(ASSETS).and_then(|n| n.strip_prefix('/'));
        let image = self
            .images
            .iter()
            .find(|image| Some(image.name.as_str()) == name);
        let bytes = image.ok_or(Unshown::Missing)?.bytes.clone();
        let size = bytes.len() as u64;
        if size > IMAGE_LIMIT || self.embedded + size > DOCUMENT_IMAGES_LIMIT {
            return Err(Unshown::TooLarge);
        }
        let mime = image_mime(&bytes).ok_or(Unshown::Unsupported)?;
        self.embedded += size;
        Ok(ImageOutcome::Embedded { mime, bytes })
    }
}
