//! Files made to exhaust the memory of whoever draws their cover.

use super::codecs;

use codecs::{ascii85, codestream, jbig2, jpx, striped, zlib};

use super::*;
use crate::images::within_limit;

/// A gray image declaring `side`, with `extra` entries and a single byte of
/// data: the size is only what it says.
fn image(writer: &mut Writer, (width, height): (u32, u32), extra: &str) -> usize {
    let dict = format!(
        "/Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceGray /BitsPerComponent 8 {extra}"
    );
    writer.stream(&dict, b"x")
}

fn form(writer: &mut Writer, resources: &str, content: &str) -> usize {
    let dict =
        format!("/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Resources << {resources} >>");
    writer.stream(&dict, content.as_bytes())
}

/// An image whose dictionary says 2 × 2 and whose `data` has a size of its own,
/// the one the codec `filter` decodes.
fn coded(writer: &mut Writer, filter: &str, data: &[u8]) -> usize {
    coded_as(writer, &format!("/{filter}"), data)
}

/// [`coded`] with `filter` written as it goes in the dictionary.
fn coded_as(writer: &mut Writer, filter: &str, data: &[u8]) -> usize {
    let dict = format!(
        "/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter {filter}"
    );
    writer.stream(&dict, data)
}

/// A CCITT image declaring little, decoded `columns` wide. `size` stands for
/// what it reserves: when it is huge, so is the image; else it is 2 × 2.
fn fax(writer: &mut Writer, via: Via, size: (u32, u32)) -> usize {
    let huge = within_limit(size).is_err();
    let (height, parms) = match (via, huge) {
        (Via::Ccitt, true) => (size.1, format!("/DecodeParms << /Columns {} >>", size.0)),
        // 1728 × 57 871 is just over the limit.
        (Via::CcittDefault, true) => (57_871, String::new()),
        _ => (2, String::new()),
    };
    let dict = format!(
        "/Type /XObject /Subtype /Image /Width 2 /Height {height} /ImageMask true /Filter /CCITTFaxDecode {parms}"
    );
    writer.stream(&dict, b"x")
}

/// A JPEG 2000 image of an ordinary size, whose shape is what costs when
/// `size` is huge: 100 components, or 40 000 tiles of one pixel.
fn shaped_jpx(writer: &mut Writer, via: Via, size: (u32, u32)) -> usize {
    let huge = within_limit(size).is_err();
    let side = (200, 200);
    let (tile, components) = match (via, huge) {
        (Via::JpxTiles, true) => ((1, 1), 1),
        (Via::JpxComponents, true) => (side, 100),
        _ => (side, 1),
    };
    coded(writer, "JPXDecode", &codestream(side, tile, components))
}

/// The ways a page reaches an image.
#[derive(Debug, Clone, Copy)]
enum Via {
    XObject,
    Form,
    SoftMask,
    StencilMask,
    Pattern,
    Inline,
    SoftMaskGroup,
    Annotation,
    Glyph,
    /// A small dictionary over a JPEG 2000 stream that says `size`.
    Jpx,
    /// The same over a JBIG2 stream.
    Jbig2,
    /// Type 3 fonts whose resources name every one of them: each is checked once,
    /// or the paths through them grow as a factorial.
    GlyphCycle,
    /// A Type 3 font written in the page's `/Font`, after another one.
    InlineFont,
    /// An annotation that follows a null entry of `/Annots`.
    AnnotationAfterNull,
    /// A CCITT image whose `/Columns` is wider than its dictionary says.
    Ccitt,
    /// A CCITT image with the 1728 columns of the default, and very tall.
    CcittDefault,
    /// A JPEG 2000 codestream with more components than a picture has.
    JpxComponents,
    /// A JPEG 2000 codestream cut into too many tiles.
    JpxTiles,
    /// The huge JPEG 2000 codestream compressed with Flate.
    FlateJpx,
    /// The huge JBIG2 page written in ASCII85.
    A85Jbig2,
    /// A JBIG2 page whose height only its end of stripe says.
    Stripes,
}

const EVERY_WAY: [Via; 21] = [
    Via::XObject,
    Via::Form,
    Via::SoftMask,
    Via::StencilMask,
    Via::Pattern,
    Via::Inline,
    Via::SoftMaskGroup,
    Via::Annotation,
    Via::Glyph,
    Via::Jpx,
    Via::Jbig2,
    Via::GlyphCycle,
    Via::InlineFont,
    Via::AnnotationAfterNull,
    Via::Ccitt,
    Via::CcittDefault,
    Via::JpxComponents,
    Via::JpxTiles,
    Via::FlateJpx,
    Via::A85Jbig2,
    Via::Stripes,
];

const SHOW: &str = "q 612 0 0 792 0 0 cm /Im Do Q";

/// How many fonts name one another in [`Via::GlyphCycle`].
const FONTS: usize = 11;

/// A `/Font` entry naming the [`FONTS`] objects from `first` on.
fn every_font(first: usize) -> String {
    let names = (0..FONTS).map(|n| format!("/F{n} {} 0 R", first + n));
    format!("/Font << {} >>", names.collect::<Vec<_>>().join(" "))
}

/// The resources and content of a page.
type Parts = (String, String);

fn shown(id: usize) -> String {
    format!("/XObject << /Im {id} 0 R >>")
}

/// The resources and content of a page that reaches an image declaring `size`.
fn page_parts(writer: &mut Writer, via: Via, size: (u32, u32)) -> Parts {
    let painted = |resources: String| (resources, SHOW.to_string());
    match via {
        Via::XObject => painted(shown(image(writer, size, ""))),
        Via::Form => in_form(writer, size),
        Via::SoftMask => painted(masked(writer, size, "SMask")),
        Via::StencilMask => painted(masked(writer, size, "Mask")),
        Via::Pattern => in_pattern(writer, size),
        Via::Inline => inline(size),
        Via::SoftMaskGroup => in_group(writer, size),
        Via::Annotation | Via::AnnotationAfterNull => (String::new(), String::new()),
        Via::Glyph => in_glyph(writer, size, 1),
        Via::GlyphCycle => in_glyph(writer, size, FONTS),
        Via::InlineFont => in_inline_font(writer, size),
        // Every way left is an image for a codec.
        _ => painted(shown(codec_image(writer, via, size))),
    }
}

/// The image of a way that goes through a codec.
fn codec_image(writer: &mut Writer, via: Via, size: (u32, u32)) -> usize {
    match via {
        Via::Jpx => coded(writer, "JPXDecode", &jpx(size)),
        Via::Jbig2 => coded(writer, "JBIG2Decode", &jbig2(size)),
        Via::Ccitt | Via::CcittDefault => fax(writer, via, size),
        Via::FlateJpx => coded_as(writer, "[/FlateDecode /JPXDecode]", &zlib(&jpx(size))),
        Via::A85Jbig2 => coded_as(writer, "[/A85 /JBIG2Decode]", &ascii85(&jbig2(size))),
        Via::Stripes => coded(writer, "JBIG2Decode", &striped(ending_at(size))),
        _ => shaped_jpx(writer, via, size),
    }
}

fn in_form(writer: &mut Writer, size: (u32, u32)) -> Parts {
    let inner = image(writer, size, "");
    let outer = form(writer, &shown(inner), SHOW);
    (shown(outer), "/Im Do".into())
}

/// A small image whose mask, under `key`, declares `size`.
fn masked(writer: &mut Writer, size: (u32, u32), key: &str) -> String {
    let mask = image(writer, size, "");
    shown(image(writer, (2, 2), &format!("/{key} {mask} 0 R")))
}

fn in_pattern(writer: &mut Writer, size: (u32, u32)) -> Parts {
    let inner = image(writer, size, "");
    let dict = format!(
        "/Type /Pattern /PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 612 792] /XStep 612 /YStep 792 /Resources << {} >>",
        shown(inner)
    );
    let pattern = writer.stream(&dict, SHOW.as_bytes());
    let content = "/Pattern cs /P scn 0 0 612 792 re f";
    (format!("/Pattern << /P {pattern} 0 R >>"), content.into())
}

fn inline((width, height): (u32, u32)) -> Parts {
    let content = format!("q 612 0 0 792 0 0 cm BI /W {width} /H {height} /CS /G /BPC 8 ID x EI Q");
    (String::new(), content)
}

/// An image inside the group of a soft mask.
fn in_group(writer: &mut Writer, size: (u32, u32)) -> Parts {
    let inner = image(writer, size, "");
    let dict = format!(
        "/Type /XObject /Subtype /Form /BBox [0 0 612 792] /Group << /S /Transparency /CS /DeviceGray >> /Resources << {} >>",
        shown(inner)
    );
    let group = writer.stream(&dict, SHOW.as_bytes());
    let state = format!("/ExtGState << /G << /SMask << /S /Luminosity /G {group} 0 R >> >> >>");
    (state, "/G gs 0 0 612 792 re f".into())
}

/// A Type 3 font whose only glyph shows an image declaring `size`, with
/// `more` among its resources.
fn type3_font(writer: &mut Writer, size: (u32, u32), more: &str) -> String {
    let inner = image(writer, size, "");
    let glyph = writer.stream("", b"1000 0 d0 q 1000 0 0 1000 0 0 cm /Im Do Q");
    format!(
        "<< /Type /Font /Subtype /Type3 /FontBBox [0 0 1000 1000] /FontMatrix [0.001 0 0 0.001 0 0] /FirstChar 65 /LastChar 65 /Widths [1000] /Encoding << /Differences [65 /a] >> /CharProcs << /a {glyph} 0 R >> /Resources << {} {more} >> >>",
        shown(inner)
    )
}

const SHOW_GLYPH: &str = "BT /T 500 Tf 50 100 Td (A) Tj ET";

/// An image inside a glyph of `fonts` Type 3 fonts, which name one another
/// when there is more than one.
fn in_glyph(writer: &mut Writer, size: (u32, u32), fonts: usize) -> Parts {
    // The image and the glyph come first, then the fonts.
    let first = writer.objects.len() + 3;
    let cycle = if fonts > 1 {
        every_font(first)
    } else {
        String::new()
    };
    let font = type3_font(writer, size, &cycle).into_bytes();
    writer.objects.extend(std::iter::repeat_n(font, fonts));
    (format!("/Font << /T {first} 0 R >>"), SHOW_GLYPH.into())
}

fn in_inline_font(writer: &mut Writer, size: (u32, u32)) -> Parts {
    let font = type3_font(writer, size, "");
    let other = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>";
    (
        format!("/Font << /H {other} /T {font} >>"),
        SHOW_GLYPH.into(),
    )
}

/// A one-page PDF that reaches, `via` that way, an image declaring `size`.
fn pdf_reaching(via: Via, size: (u32, u32)) -> Vec<u8> {
    let mut writer = Writer::default();
    let (resources, content) = page_parts(&mut writer, via, size);
    writer.document(&[content.into_bytes()], &resources, "<< >>");
    if matches!(via, Via::Annotation) {
        annotate(&mut writer, size, "");
    }
    if matches!(via, Via::AnnotationAfterNull) {
        annotate(&mut writer, size, "null ");
    }
    if matches!(via, Via::Glyph | Via::GlyphCycle | Via::InlineFont) {
        drop_standard_fonts(&mut writer);
    }
    writer.finish()
}

fn page_of(writer: &mut Writer) -> &mut Vec<u8> {
    let mut objects = writer.objects.iter_mut();
    let page = objects.find(|object| object.starts_with(b"<< /Type /Page "));
    page.expect("the page")
}

/// Leaves the page of `writer` with its own `/Font` only: the first of two
/// keys would hide the second.
fn drop_standard_fonts(writer: &mut Writer) {
    let page = page_of(writer);
    let text = String::from_utf8(page.clone()).unwrap();
    let start = text.find("/Font ").unwrap();
    let end = start + text[start..].find(" 0 R ").unwrap() + " 0 R ".len();
    page.drain(start..end);
}

/// Gives the page of `writer` an annotation whose appearance shows an image.
fn annotate(writer: &mut Writer, size: (u32, u32), before: &str) {
    let inner = image(writer, size, "");
    let appearance = form(writer, &format!("/XObject << /Im {inner} 0 R >>"), SHOW);
    let annotation = writer.add(format!(
        "<< /Type /Annot /Subtype /Stamp /Rect [0 0 612 792] /AP << /N {appearance} 0 R >> >>"
    ));
    let page = page_of(writer);
    let end = page.len() - 2;
    page.splice(
        end..end,
        format!("/Annots [{before}{annotation} 0 R] ").bytes(),
    );
}

/// Images named, but never drawn as one.
fn assert_unused_keep_the_cover(size: (u32, u32)) {
    let unused = never_drawn(size).map(|(name, pdf)| (name, cover(Format::Pdf, &pdf).is_some()));
    assert_eq!(
        unused,
        [("declared", true), ("pattern", true), ("form", true)]
    );
}

#[test]
fn a_pdf_page_that_declares_a_huge_image_has_no_cover() {
    // Just over the limit: refused by the rule, and harmless if it were not.
    let huge = (10_001, 10_000);
    assert_unused_keep_the_cover(huge);

    let drawn = EVERY_WAY.map(|via| (via, cover(Format::Pdf, &pdf_reaching(via, huge)).is_some()));
    let controls = EVERY_WAY.map(|via| {
        (
            via,
            cover(Format::Pdf, &pdf_reaching(via, (2, 2))).is_some(),
        )
    });

    assert_eq!(
        format!("{drawn:?}"),
        format!("{:?}", EVERY_WAY.map(|via| (via, false)))
    );
    assert_eq!(
        format!("{controls:?}"),
        format!("{:?}", EVERY_WAY.map(|via| (via, true)))
    );
}

/// Pages that name a huge image without ever drawing it as one.
fn never_drawn(size: (u32, u32)) -> [(&'static str, Vec<u8>); 3] {
    let page = |name: &'static str, use_it: fn(&mut Writer, (u32, u32)) -> Parts| {
        let mut writer = Writer::default();
        let (resources, content) = use_it(&mut writer, size);
        writer.document(&[content.into_bytes()], &resources, "<< >>");
        (name, writer.finish())
    };
    [
        page("declared", |writer, size| {
            (shown(image(writer, size, "")), String::new())
        }),
        page("pattern", |writer, size| {
            let jpx = coded(writer, "JPXDecode", &jpx(size));
            let content = "/Pattern cs /P scn 0 0 612 792 re f";
            (format!("/Pattern << /P {jpx} 0 R >>"), content.into())
        }),
        page("form", |writer, size| {
            let dict = "/Type /XObject /Width 2 /Height 2 /Filter /JPXDecode";
            (shown(writer.stream(dict, &jpx(size))), "/Im Do".into())
        }),
    ]
}

/// The width and last row of a striped page of `size`.
fn ending_at((width, height): (u32, u32)) -> (u32, u32) {
    (width, height - 1)
}

/// A red page with a 100 × 100 image of `filter` and `data` on its lower half.
fn scan(filter: &str, data: &[u8]) -> Vec<u8> {
    let mut writer = Writer::default();
    let dict = format!(
        "/Type /XObject /Subtype /Image /Width 100 /Height 100 /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter {filter}"
    );
    let image = writer.stream(&dict, data);
    let content = b"1 0 0 rg 0 0 612 792 re f q 612 0 0 396 0 0 cm /Im Do Q".to_vec();
    writer.document(&[content], &shown(image), "<< >>");
    writer.finish()
}

/// Scans as they come, none of them large.
fn scans() -> Vec<(&'static str, Vec<u8>)> {
    let mut scans = plain_scans();
    scans.extend(filtered_scans());
    scans
}

/// Images whose data is right behind the codec.
fn plain_scans() -> Vec<(&'static str, Vec<u8>)> {
    let jbig2 = jbig2((100, 100));
    let trailing = [&jbig2[..], b"\n\0\0bytes after the last segment"].concat();
    vec![
        ("trailing bytes", scan("/JBIG2Decode", &trailing)),
        ("stripes", scan("/JBIG2Decode", &striped((100, 99)))),
    ]
}

/// Images with another filter in front of the codec.
fn filtered_scans() -> Vec<(&'static str, Vec<u8>)> {
    let (jpx, jbig2) = (jpx((100, 100)), jbig2((100, 100)));
    let a85_jpx = scan("[/ASCII85Decode /JPXDecode]", &ascii85(&jpx));
    let a85_jbig2 = scan("[/A85 /JBIG2Decode]", &ascii85(&jbig2));
    // What the check cannot read is left to the decoder.
    let unknown = scan("[/RunLengthDecode /JPXDecode]", b"x");
    vec![
        ("flate jpx", scan("[/FlateDecode /JPXDecode]", &zlib(&jpx))),
        ("flate jbig2", scan("[/Fl /JBIG2Decode]", &zlib(&jbig2))),
        ("ascii85 jpx", a85_jpx),
        ("ascii85 jbig2", a85_jbig2),
        ("unknown filter", unknown),
    ]
}

#[test]
fn ordinary_scans_keep_their_cover() {
    for (name, pdf) in scans() {
        let jpeg = cover(Format::Pdf, &pdf).unwrap_or_else(|| panic!("no cover: {name}"));
        let image = decoded(&jpeg);
        assert_eq!(image.dimensions(), (480, 621), "{name}");
        // The page above the image.
        assert_color(&image, (240, 150), RED);
    }
}
