//! The document an RTF builds, block by block (spec 15, "Do RTF ao modelo
//! de documento").

use super::state::Emphasis;
use super::tables::Table;
use crate::model::{Block, Inline};
use crate::readers::{Item, Numbered, Piece, group_lists, merge_inlines};

/// The blocks read so far and the paragraph being read.
#[derive(Default)]
pub struct Builder {
    pieces: Vec<Piece>,
    paragraph: Vec<Inline>,
    /// Where the paragraphs sit in a list, if they are list items.
    pub list: Option<Numbered>,
    /// Whether the paragraphs are in a table cell (`\intbl`).
    pub in_table: bool,
    /// The address and the text of the link being read.
    link: Option<(String, Vec<Inline>)>,
    pub table: Table,
    /// The heading level of the paragraphs, from 1, if they are headings.
    pub heading: Option<u8>,
}

impl Builder {
    /// A run of `text` with `emphasis`.
    pub fn text(&mut self, text: &str, emphasis: Emphasis) {
        let mut inline = Inline::Text(text.to_string());
        if emphasis.italic {
            inline = Inline::Italic(vec![inline]);
        }
        if emphasis.bold {
            inline = Inline::Bold(vec![inline]);
        }
        match &mut self.link {
            Some((_, content)) => content.push(inline),
            None => self.paragraph.push(inline),
        }
    }

    /// A link to `target` starts.
    pub fn start_link(&mut self, target: String) {
        self.link = Some((target, Vec::new()));
    }

    /// The link being read ends.
    pub fn end_link(&mut self) {
        let Some((target, content)) = self.link.take() else {
            return;
        };
        let content = merge_inlines(content);
        if !content.is_empty() {
            self.paragraph.push(Inline::Link { target, content });
        }
    }

    /// Ends the paragraph being read; an empty one is dropped.
    pub fn end_paragraph(&mut self) {
        let target = self.link.as_ref().map(|(target, _)| target.clone());
        self.end_link();
        self.link = target.map(|target| (target, Vec::new()));
        let inlines = merge_inlines(std::mem::take(&mut self.paragraph));
        if self.in_table {
            return self.table.paragraph(inlines);
        }
        if inlines.is_empty() {
            return;
        }
        self.end_table();
        let blocks = vec![self.block_of(inlines)];
        // A numbered heading (Word and LibreOffice outline numbering) is a
        // heading, not a list item.
        let list = self.list.filter(|_| self.heading.is_none());
        self.pieces.push(match list {
            Some(numbered) => Piece::Item(Item { numbered, blocks }),
            None => Piece::Blocks(blocks),
        });
    }

    /// A paragraph of `inlines`, or a heading.
    fn block_of(&self, content: Vec<Inline>) -> Block {
        match self.heading {
            Some(level) => Block::Heading { level, content },
            None => Block::Paragraph(content),
        }
    }

    /// `\line`.
    pub fn line_break(&mut self) {
        match &mut self.link {
            Some((_, content)) => content.push(Inline::LineBreak),
            None => self.paragraph.push(Inline::LineBreak),
        }
    }

    /// `\page`: it ends the paragraph being read.
    pub fn page_break(&mut self) {
        self.block(Block::PageBreak);
    }

    /// An image: it ends the paragraph being read.
    pub fn image(&mut self, image: Block) {
        self.block(image);
    }

    /// A block of its own, after the paragraph being read.
    fn block(&mut self, block: Block) {
        self.end_paragraph();
        self.end_table();
        self.pieces.push(Piece::Blocks(vec![block]));
    }

    /// `\cell`: the paragraph being read ends the cell.
    pub fn end_cell(&mut self) {
        let inlines = merge_inlines(std::mem::take(&mut self.paragraph));
        self.table.paragraph(inlines);
        self.table.end_cell();
    }

    /// `\row`.
    pub fn end_row(&mut self) {
        self.table.end_row();
    }

    fn end_table(&mut self) {
        if let Some(table) = self.table.take() {
            self.pieces.push(Piece::Blocks(vec![table]));
        }
    }

    /// The blocks of the document, the last paragraph ended.
    pub fn finish(mut self) -> Vec<Block> {
        self.end_paragraph();
        self.end_table();
        group_lists(self.pieces)
    }
}
