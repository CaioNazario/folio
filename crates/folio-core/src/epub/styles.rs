//! The CSS of a chapter (spec 14, "CSS do livro"): its sheets and its
//! `<style>`s, in order, with their references to the book resolved.

use super::css::{Reference, rewrite_css};
use super::files::BookFiles;
use super::font_scope::scope_fonts;
use super::package::resolve;
use crate::readers::Element;

/// How deep `@import`s are followed.
const MAX_IMPORT_DEPTH: u32 = 4;

/// The CSS of the chapter at `chapter`, from the `<head>` of `document`,
/// the fonts of the book under `font_prefix`.
pub fn book_css(
    document: &Element,
    chapter: &str,
    files: &mut BookFiles,
    font_prefix: &str,
) -> String {
    let css = chapter_css(document, chapter, files);
    scope_fonts(&css, font_prefix)
}

fn chapter_css(document: &Element, chapter: &str, files: &mut BookFiles) -> String {
    let Some(head) = document.child("head") else {
        return String::new();
    };
    let sheets = head
        .elements()
        .filter_map(|element| match element.name.as_str() {
            "link" if is_stylesheet(element) => {
                sheet(files, &resolve(chapter, element.attribute("href")?)?, 0)
            }
            "style" => Some(css_in(files, chapter, &element.text(), 0)),
            _ => None,
        });
    sheets.collect::<Vec<_>>().join("\n")
}

fn is_stylesheet(link: &Element) -> bool {
    link.attribute("rel").is_some_and(|rel| {
        rel.split_whitespace()
            .any(|r| r.eq_ignore_ascii_case("stylesheet"))
    })
}

/// The sheet at `path`, reached through `depth` imports.
fn sheet(files: &mut BookFiles, path: &str, depth: u32) -> Option<String> {
    let css = files.text(path)?;
    Some(css_in(files, path, &css, depth))
}

/// `css`, written in the file at `base`, with its references resolved.
fn css_in(files: &mut BookFiles, base: &str, css: &str, depth: u32) -> String {
    rewrite_css(css, &mut |reference| match reference {
        Reference::Import(href) if depth < MAX_IMPORT_DEPTH => {
            sheet(files, &resolve(base, &href)?, depth + 1)
        }
        Reference::Import(_) => None,
        Reference::Url(url) => files.css_url(base, &url),
    })
}
