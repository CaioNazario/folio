//! The XHTML of a chapter, written block by block as each is consumed.

use super::BookChapter;
use super::figures;
use super::marks::{ChapterMarks, Placed, PlacedPage};
use super::text::xml;
use crate::model::{Block, Inline};
use crate::writers::image_extension;

/// An image a chapter shows, to be written next to it.
pub struct Image {
    /// Relative to `EPUB/`.
    pub href: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
}

/// The XHTML document of `chapter`, in `language`, and its images. The
/// book has `images_before` images in the chapters before this one.
pub fn document(
    chapter: BookChapter,
    marks: &ChapterMarks,
    language: &str,
    images_before: usize,
) -> (String, Vec<Image>) {
    let mut body = Body {
        images_before,
        text_label: figures::text_label(language),
        ..Body::default()
    };
    body.chapter(chapter.blocks, marks);
    let xhtml = format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<html xmlns="http://www.w3.org/1999/xhtml"{ops} lang="{language}" xml:lang="{language}">"#,
            r#"<head><title>{title}</title><link rel="stylesheet" type="text/css" href="style.css"/></head>"#,
            "<body>{body}</body></html>",
        ),
        ops = ops_namespace(marks),
        language = xml(language),
        title = xml(&chapter.title),
        body = body.out,
    );
    (xhtml, body.images)
}

/// The namespace of `epub:type`, declared by a chapter with page breaks.
fn ops_namespace(marks: &ChapterMarks) -> &'static str {
    match marks.pages() {
        [] => "",
        _ => r#" xmlns:epub="http://www.idpf.org/2007/ops""#,
    }
}

/// What goes inside `<body>`.
#[derive(Default)]
struct Body {
    out: String,
    /// Inside an `<a>`, which cannot hold another.
    linked: bool,
    /// The id of the next element opened.
    id: Option<String>,
    images: Vec<Image>,
    images_before: usize,
    /// The summary of the collapsed text of an image.
    text_label: &'static str,
}

impl Body {
    /// The blocks of a chapter, each after its marks; the last marks may be
    /// at the chapter's end.
    fn chapter(&mut self, blocks: Vec<Block>, marks: &ChapterMarks) {
        let mut rest = marks.placed();
        let mut pages = marks.pages().iter().peekable();
        for (index, group) in figures::grouped(blocks, |index| marks.parts(index)) {
            while let Some(page) = pages.next_if(|page| page.before <= index) {
                self.page(page);
            }
            let here = rest.iter().take_while(|mark| mark.before <= index).count();
            let (now, later) = rest.split_at(here);
            rest = later;
            self.marked(group, now);
        }
        self.anchors(rest);
    }

    fn page(&mut self, page: &PlacedPage) {
        let (id, label) = (&page.id, xml(&page.label));
        let element = format!(
            r#"<div epub:type="pagebreak" role="doc-pagebreak" id="{id}" aria-label="{label}"></div>"#
        );
        self.out.push_str(&element);
    }

    /// A block, or the two of a figure, after its marks. A heading or a
    /// paragraph holds the first one as its own id.
    fn marked(&mut self, group: Vec<Block>, marks: &[Placed]) {
        let first = group.first();
        let holds_id = matches!(first, Some(Block::Heading { .. } | Block::Paragraph(_)));
        let own = marks.first().filter(|_| holds_id);
        self.anchors(&marks[usize::from(own.is_some())..]);
        self.id = own.map(|mark| mark.id.clone());
        self.group(group);
    }

    fn group(&mut self, group: Vec<Block>) {
        if group.len() > 1 {
            return self.figure(group);
        }
        self.blocks(group);
    }

    fn anchors(&mut self, marks: &[Placed]) {
        for mark in marks {
            let anchor = format!(r#"<div id="{}"></div>"#, mark.id);
            self.out.push_str(&anchor);
        }
    }

    fn blocks(&mut self, blocks: Vec<Block>) {
        for block in blocks {
            self.block(block);
        }
    }

    fn block(&mut self, block: Block) {
        match block {
            Block::Heading { level, content } => {
                let tag = format!("h{}", level.clamp(1, 6));
                self.wrapped(&tag, |body| body.inlines(content));
            }
            Block::Paragraph(content) => self.wrapped("p", |body| body.inlines(content)),
            Block::List { ordered, items } => self.list(ordered, items),
            Block::Quote(inner) => self.wrapped("blockquote", |body| body.blocks(inner)),
            Block::Code { text, .. } => self.wrapped("pre", |body| body.code(&text)),
            Block::Table { rows } => self.wrapped("table", |body| body.rows(rows)),
            Block::Separator => self.out.push_str("<hr/>"),
            Block::Image { ref mime, .. } if media_type(mime).is_some() => self.figure(vec![block]),
            Block::Image { alt, .. } => self.alt_text(&alt),
            Block::PageBreak => {}
        }
    }

    /// An image, with the caption before or after it, if it has one.
    fn figure(&mut self, blocks: Vec<Block>) {
        let text = figures::text_lines(&blocks);
        self.wrapped("figure", |body| {
            for block in blocks {
                body.figure_part(block);
            }
        });
        if let Some(lines) = text {
            self.collapsed(&lines);
        }
    }

    /// `lines`, closed until the reader opens them.
    fn collapsed(&mut self, lines: &[String]) {
        let lines: Vec<String> = lines.iter().map(|line| xml(line)).collect();
        self.wrapped("details", |body| {
            body.wrapped("summary", |body| body.out.push_str(body.text_label));
            body.wrapped("p", |body| body.out.push_str(&lines.join("<br/>")));
        });
    }

    fn figure_part(&mut self, block: Block) {
        match block {
            Block::Image { bytes, mime, alt } => self.image(bytes, &mime, &alt),
            Block::Paragraph(content) => self.wrapped("figcaption", |body| body.inlines(content)),
            _ => {}
        }
    }

    fn image(&mut self, bytes: Vec<u8>, mime: &str, alt: &str) {
        let Some(media_type) = media_type(mime) else {
            return self.alt_text(alt);
        };
        let number = self.images_before + self.images.len() + 1;
        let href = format!("images/image-{number:03}.{}", image_extension(media_type));
        let width = figures::width_em(&bytes);
        let style = width.map(|em| format!(r#" style="width: {em:.1}em""#));
        let style = style.unwrap_or_default();
        let img = format!(r#"<img src="{href}" alt="{}"{style}/>"#, xml(alt));
        self.out.push_str(&img);
        self.images.push(Image {
            href,
            media_type,
            bytes,
        });
    }

    /// What stands for an image the book cannot hold: its alternative text
    /// in brackets, as in the TXT; nothing when it has none.
    fn alt_text(&mut self, alt: &str) {
        if alt.is_empty() {
            return;
        }
        self.wrapped("p", |body| body.text(&format!("[{alt}]")));
    }

    /// What `content` writes, inside the element `tag`.
    fn wrapped(&mut self, tag: &str, content: impl FnOnce(&mut Self)) {
        let id = self.id.take().map(|id| format!(r#" id="{id}""#));
        let id = id.unwrap_or_default();
        self.out.push_str(&format!("<{tag}{id}>"));
        content(self);
        self.out.push_str(&format!("</{tag}>"));
    }

    fn list(&mut self, ordered: bool, items: Vec<Vec<Block>>) {
        let tag = if ordered { "ol" } else { "ul" };
        self.wrapped(tag, |body| {
            for item in items {
                body.wrapped("li", |body| body.blocks(item));
            }
        });
    }

    fn rows(&mut self, rows: Vec<Vec<Vec<Inline>>>) {
        for row in rows {
            self.wrapped("tr", |body| body.cells(row));
        }
    }

    fn cells(&mut self, cells: Vec<Vec<Inline>>) {
        for cell in cells {
            self.wrapped("td", |body| body.inlines(cell));
        }
    }

    fn inlines(&mut self, content: Vec<Inline>) {
        for inline in content {
            self.inline(inline);
        }
    }

    fn inline(&mut self, inline: Inline) {
        match inline {
            Inline::Text(text) => self.text(&text),
            Inline::Bold(content) => self.wrapped("strong", |body| body.inlines(content)),
            Inline::Italic(content) => self.wrapped("em", |body| body.inlines(content)),
            Inline::Code(code) => self.code(&code),
            Inline::Link { target, content } => self.link(&target, content),
            Inline::LineBreak => self.out.push_str("<br/>"),
        }
    }

    fn code(&mut self, code: &str) {
        self.wrapped("code", |body| body.text(code));
    }

    fn text(&mut self, text: &str) {
        self.out.push_str(&xml(text));
    }

    /// A link to the web or to an e-mail address; any other target, or a
    /// link inside another, leaves only its text.
    fn link(&mut self, target: &str, content: Vec<Inline>) {
        if self.linked || !is_web_or_mail(target) {
            return self.inlines(content);
        }
        self.out.push_str(&format!(r#"<a href="{}">"#, xml(target)));
        self.linked = true;
        self.inlines(content);
        self.linked = false;
        self.out.push_str("</a>");
    }
}

/// The image types an EPUB takes as they are.
const IMAGE_TYPES: [&str; 5] = [
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/svg+xml",
];

pub fn media_type(mime: &str) -> Option<&'static str> {
    IMAGE_TYPES.into_iter().find(|known| *known == mime)
}

fn is_web_or_mail(target: &str) -> bool {
    let scheme = target.split_once(':').map_or("", |(scheme, _)| scheme);
    ["http", "https", "mailto"]
        .iter()
        .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
}
