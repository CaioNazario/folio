//! Readers: turn a file of one format into the document model (spec 07,
//! "Leitores"). They work on bytes and never touch the disk.

mod decode;
mod docx;
mod error;
mod image;
mod keywords;
mod md;
mod odf_meta;
mod odt;
mod office_protection;
mod pdf;
#[cfg(test)]
mod property_limit_tests;
mod rtf;
mod txt;
mod zip_limits;

pub use decode::{decode_text, decode_text_start};
pub(crate) use docx::MAX_PACKAGE_NODES;
pub(crate) use docx::read_docx_paged_metadata;
#[cfg(test)]
pub(crate) use docx::test_docx;
pub(crate) use docx::{
    Element, Item, Node, Numbered, Package, Piece, core_metadata, group_lists, merge_inlines,
    parse_with_entities,
};
pub use docx::{read_docx, read_docx_metadata};
pub use error::ReadError;
pub use image::image_mime;
pub(crate) use md::options as markdown_options;
pub(crate) use md::plain_text as inline_text;
pub use md::{ImageLookup, read_md, read_md_with};
pub(crate) use odf_meta::odf_metadata;
pub(crate) use odt::read_odt_paged_metadata;
#[cfg(test)]
pub(crate) use odt::test_odt;
pub(crate) use odt::{
    OdtFramePlacement, OdtLine, OdtPageArea, OdtPageMaster, OdtPageText, OdtPagedSource,
    ParagraphAlignment, ParagraphLength, ParagraphStyle, VisualBlock, VisualCell, VisualContent,
    VisualFace, VisualImage, VisualList, VisualParagraph, VisualRun, VisualTable,
    read_odt_paged_source,
};
pub use odt::{read_odt, read_odt_metadata};
pub use office_protection::package_bytes;
pub(crate) use pdf::{
    CoverSize as PdfCoverSize, first_page as pdf_first_page, metadata_of as pdf_metadata_of,
    open_owned as open_pdf_owned,
};
pub use pdf::{OutlineEntry, PdfBook, read_pdf_book};
#[cfg(test)]
pub(crate) use pdf::{glyphs_of as pdf_glyphs, images_of as pdf_images, test_pdf};
pub use pdf::{needs_password as pdf_needs_password, read_pdf, read_pdf_metadata, read_pdf_with};
pub use rtf::{read_rtf, read_rtf_metadata};
pub use txt::read_txt;
pub use zip_limits::check_inflated;
