use std::collections::HashSet;

use crate::model::Block;
use crate::readers::{OdtPagedSource, ReadError};
use crate::writers::image_size::image_size;

const MAX_IMAGE_PIXELS: u64 = 10_000_000;
const MAX_TOTAL_PIXELS: u64 = 20_000_000;

pub(super) fn check_images(source: &OdtPagedSource) -> Result<(), ReadError> {
    let mut budget = ImageBudget::default();
    budget.add_blocks(&source.model.blocks)?;
    if let Some(master) = &source.master {
        let areas = [&master.header, &master.footer]
            .into_iter()
            .chain(master.first_header.iter())
            .chain(master.first_footer.iter());
        for area in areas {
            budget.add_blocks(&area.blocks)?;
        }
    }
    Ok(())
}

#[derive(Default)]
struct ImageBudget<'a> {
    seen: HashSet<&'a [u8]>,
    pixels: u64,
}

impl<'a> ImageBudget<'a> {
    fn add_blocks(&mut self, blocks: &'a [Block]) -> Result<(), ReadError> {
        for block in blocks {
            match block {
                Block::Image { bytes, .. } => self.add_image(bytes)?,
                Block::List { items, .. } => {
                    items.iter().try_for_each(|item| self.add_blocks(item))?;
                }
                Block::Quote(blocks) => self.add_blocks(blocks)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn add_image(&mut self, bytes: &'a [u8]) -> Result<(), ReadError> {
        if !self.seen.insert(bytes) {
            return Ok(());
        }
        let (width, height) = image_size(bytes)
            .filter(|(width, height)| *width != 0 && *height != 0)
            .ok_or_else(|| ReadError::Failed("ODT image dimensions unavailable".into()))?;
        let pixels = u64::from(width) * u64::from(height);
        if pixels > MAX_IMAGE_PIXELS || self.pixels + pixels > MAX_TOTAL_PIXELS {
            return Err(ReadError::Failed("ODT image pixel limit exceeded".into()));
        }
        self.pixels += pixels;
        Ok(())
    }
}

const MAX_PAGES: usize = 128;
const MAX_PDF_BYTES: usize = 32 * 1024 * 1024;

pub(super) fn check_pages(pages: usize) -> Result<(), ReadError> {
    if pages > MAX_PAGES {
        return Err(ReadError::Failed("ODT page limit exceeded".into()));
    }
    Ok(())
}

pub(super) fn check_pdf_bytes(bytes: usize) -> Result<(), ReadError> {
    if bytes > MAX_PDF_BYTES {
        return Err(ReadError::Failed("ODT PDF size limit exceeded".into()));
    }
    Ok(())
}
