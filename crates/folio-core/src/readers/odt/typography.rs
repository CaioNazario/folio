//! The typography of the document (spec 16, "Tipografia"): the faces of the
//! body and of the headings, from the named styles.

use super::styles::{FontSize, Style, Styles};
use crate::model::{Face, Typography};

/// The most heading levels the model keeps.
const MAX_HEADINGS: usize = 6;

pub fn typography_of(styles: &Styles) -> Typography {
    let body = ["Text_20_body", "Standard"]
        .into_iter()
        .find(|name| styles.has_style(name));
    let body_face = face_of(styles, body);
    let top = (1..=MAX_HEADINGS)
        .rev()
        .find(|level| styles.has_style(&heading_style(*level)))
        .unwrap_or(0);
    let headings = (1..=top)
        .map(|level| heading_face(styles, level, &body_face))
        .collect();
    Typography {
        body: body_face,
        headings,
    }
}

fn heading_style(level: usize) -> String {
    format!("Heading_20_{level}")
}

/// The face of a heading level; one the document does not style uses the
/// `Heading` style, and without it the body face.
fn heading_face(styles: &Styles, level: usize, body: &Face) -> Face {
    let own = heading_style(level);
    let name = [own.as_str(), "Heading"]
        .into_iter()
        .find(|name| styles.has_style(name));
    name.map_or_else(|| body.clone(), |name| face_of(styles, Some(name)))
}

/// The face of the style `name`, each property from the nearest style of
/// its chain (the default style last) that sets it.
fn face_of(styles: &Styles, name: Option<&str>) -> Face {
    let chain = styles.chain(name);
    let nearest = |pick: fn(&Style) -> Option<bool>| chain.iter().find_map(|s| pick(s));
    Face {
        family: family_of(styles, &chain),
        size: size_of(&chain),
        bold: nearest(|s| s.bold).unwrap_or(false),
        italic: nearest(|s| s.italic).unwrap_or(false),
    }
}

fn family_of(styles: &Styles, chain: &[&Style]) -> Option<String> {
    let name = chain.iter().find_map(|s| s.font_name.as_deref())?;
    Some(styles.font_family(name).unwrap_or(name).to_string())
}

/// The size in half-points; a percentage applies to the size of the parent.
fn size_of(chain: &[&Style]) -> Option<u16> {
    let points = chain
        .iter()
        .rev()
        .fold(None, |parent, style| match style.font_size {
            Some(FontSize::Points(points)) => Some(points),
            Some(FontSize::Percent(percent)) => parent.map(|size: f32| size * percent / 100.0),
            None => parent,
        });
    Some((points? * 2.0).round() as u16)
}
