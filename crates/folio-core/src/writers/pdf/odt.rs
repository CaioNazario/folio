mod body_image;
#[cfg(test)]
mod body_images;
mod inputs;
mod limits;
#[cfg(test)]
mod line_spacing;

use crate::readers::{ReadError, read_odt_paged_source};

const TEMPLATE: &str = include_str!("odt.typ");

/// Composes the paginated representation of an ODT in memory. An ODT with no
/// blocks gives an empty `Vec`, without composing: the stage shows the empty
/// state instead of calling the PDF viewer.
pub(crate) fn compose_odt_pdf(bytes: &[u8]) -> Result<Vec<u8>, ReadError> {
    let source = read_odt_paged_source(bytes)?;
    if source.model.blocks.is_empty() {
        return Ok(Vec::new());
    }
    limits::check_images(&source)?;
    let document = super::layout(TEMPLATE, inputs::of(&source)).map_err(ReadError::Failed)?;
    limits::check_pages(document.pages().len())?;
    let pdf = typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default())
        .map_err(|error| ReadError::Failed(format!("{error:?}")))?;
    limits::check_pdf_bytes(pdf.len())?;
    Ok(pdf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::readers::{
        read_pdf,
        test_odt::{odt, odt_styled},
    };
    use crate::writers::pdf::testing::plain_text;

    #[test]
    fn treats_typst_source_as_literal_text() {
        let text = "#assert(false)";
        let pdf = compose_odt_pdf(&odt(&format!("<text:p>{text}</text:p>"))).unwrap();
        let document = read_pdf(&pdf, None).unwrap();

        assert_eq!(plain_text(&document.blocks), text);
    }

    const NUMBERED: &str = r#"<text:list-style style:name="Num"><text:list-level-style-number text:level="1" style:num-format="1"/></text:list-style>"#;

    fn item(text: &str) -> String {
        format!("<text:list-item><text:p>{text}</text:p></text:list-item>")
    }

    /// The glyph text of the PDF in content order, glyphs joined as drawn.
    fn raw_text(pdf: &[u8]) -> String {
        crate::readers::pdf_glyphs(pdf)
            .iter()
            .map(|glyph| glyph.text.as_str())
            .collect()
    }

    #[test]
    fn composes_ordered_list_with_numbers() {
        use crate::readers::test_odt::odt_styled;

        let items: String = ["Alfa", "Beta", "Gama"].map(item).concat();
        let body = format!(r#"<text:list text:style-name="Num">{items}</text:list>"#);
        let text = raw_text(&compose_odt_pdf(&odt_styled(NUMBERED, &body)).unwrap());
        let at = |needle: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{needle} in {text:?}"))
        };

        assert!(at("1.") < at("Alfa") && at("Alfa") < at("2."));
        assert!(at("2.") < at("Beta") && at("Beta") < at("3.") && at("3.") < at("Gama"));
    }

    #[test]
    fn composes_unordered_list_with_bullets() {
        use crate::readers::test_odt::odt;

        let items: String = ["Alfa", "Beta"].map(item).concat();
        let body = format!("<text:list>{items}</text:list>");
        let text = raw_text(&compose_odt_pdf(&odt(&body)).unwrap());

        assert_eq!(text.matches('\u{2022}').count(), 2, "{text:?}");
        assert!(!text.contains("1."), "{text:?}");
        assert!(text.find('\u{2022}') < text.find("Alfa"));
    }

    /// The x of the first glyph of `needle` in the PDF's glyphs.
    fn x_of(pdf: &[u8], needle: char) -> f64 {
        let glyphs = crate::readers::pdf_glyphs(pdf);
        glyphs
            .iter()
            .find(|glyph| glyph.text.starts_with(needle))
            .unwrap()
            .x
    }

    fn cell(text: &str) -> String {
        format!("<table:table-cell><text:p>{text}</text:p></table:table-cell>")
    }

    fn row(cells: &[&str]) -> String {
        let cells: String = cells.iter().map(|text| cell(text)).collect();
        format!("<table:table-row>{cells}</table:table-row>")
    }

    /// The x of the first glyph of the first occurrence of `word`.
    fn x_of_word(pdf: &[u8], word: &str) -> f64 {
        let glyphs = crate::readers::pdf_glyphs(pdf);
        let text: String = glyphs.iter().map(|glyph| glyph.text.as_str()).collect();
        let start = text
            .find(word)
            .unwrap_or_else(|| panic!("{word} not in {text}"));
        let before = text[..start].chars().count();
        glyphs[before].x
    }

    #[test]
    fn composes_table_cells_in_reading_order() {
        let table = format!(
            "<table:table>{}{}</table:table>",
            row(&["A1", "B1"]),
            row(&["A2", "B2"])
        );
        let pdf = compose_odt_pdf(&odt(&table)).unwrap();

        assert_eq!(raw_text(&pdf), "A1B1A2B2");
        assert!((x_of_word(&pdf, "A1") - x_of_word(&pdf, "A2")).abs() < 1.0);
        assert!(x_of_word(&pdf, "A1") < x_of_word(&pdf, "B1"));
        assert!(x_of_word(&pdf, "A2") < x_of_word(&pdf, "B2"));
    }

    #[test]
    fn composes_merged_cell_spanning_columns() {
        let merged = r#"<table:table-cell table:number-columns-spanned="2"><text:p>Wide</text:p></table:table-cell><table:covered-table-cell/>"#;
        let table = format!(
            "<table:table><table:table-row>{merged}</table:table-row>{}</table:table>",
            row(&["A2", "B2"])
        );
        let pdf = compose_odt_pdf(&odt(&table)).unwrap();

        assert_eq!(raw_text(&pdf), "WideA2B2");
        assert!((x_of_word(&pdf, "Wide") - x_of_word(&pdf, "A2")).abs() < 1.0);
        assert!(x_of_word(&pdf, "B2") > x_of_word(&pdf, "A2") + 50.0);
    }

    #[test]
    fn composes_table_column_widths() {
        let columns = r#"<table:table-column table:style-name="Narrow"/><table:table-column table:style-name="Wide"/>"#;
        let table = format!("<table:table>{columns}{}</table:table>", row(&["A1", "B1"]));
        let styles = r#"<style:style style:name="Narrow" style:family="table-column"><style:table-column-properties style:column-width="2cm"/></style:style>
            <style:style style:name="Wide" style:family="table-column"><style:table-column-properties style:column-width="6cm"/></style:style>"#;
        let pdf = compose_odt_pdf(&odt_styled(styles, &table)).unwrap();

        let gap = x_of_word(&pdf, "B1") - x_of_word(&pdf, "A1");
        assert!((gap - 56.7).abs() < 2.0, "gap was {gap}");
    }

    #[test]
    fn composes_nested_list_under_its_parent_item() {
        use crate::readers::test_odt::odt;

        let child = format!("<text:list>{}</text:list>", item("Filho"));
        let parent = format!("<text:list-item><text:p>Pai</text:p>{child}</text:list-item>");
        let pdf = compose_odt_pdf(&odt(&format!("<text:list>{parent}</text:list>"))).unwrap();
        let text = raw_text(&pdf);
        let at = |needle: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{needle} in {text:?}"))
        };

        assert!(
            at("\u{2022}") < at("Pai")
                && at("Pai") < at("\u{2023}")
                && at("\u{2023}") < at("Filho")
        );
        assert!(x_of(&pdf, 'F') > x_of(&pdf, 'P'));
    }

    #[test]
    fn ordered_list_numbering_continues_across_a_page_break() {
        use crate::readers::test_odt::odt_styled;

        let items: String = (0..120).map(|_| item("Linha")).collect();
        let body = format!(r#"<text:list text:style-name="Num">{items}</text:list>"#);
        let pdf = compose_odt_pdf(&odt_styled(NUMBERED, &body)).unwrap();
        let glyphs = crate::readers::pdf_glyphs(&pdf);
        let text = raw_text(&pdf);

        assert!(
            glyphs.windows(2).any(|pair| pair[1].y < pair[0].y),
            "one page only"
        );
        let markers: Vec<&str> = text.split("Linha").take(120).collect();
        for (index, marker) in markers.iter().enumerate() {
            assert_eq!(*marker, format!("{}.", index + 1), "marker {index}");
        }
    }

    #[test]
    fn avoids_blank_first_page() {
        use crate::readers::test_odt::odt_styled;
        use hayro_interpret::hayro_syntax::Pdf;

        let style = r#"<style:style style:name="NewPage">
          <style:paragraph-properties fo:break-before="page"/>
        </style:style>"#;
        let content = r#"<text:p text:style-name="NewPage">First</text:p>
          <text:p text:style-name="NewPage">Second</text:p>"#;
        let bytes = compose_odt_pdf(&odt_styled(style, content)).unwrap();
        let page_text = plain_text(&read_pdf(&bytes, None).unwrap().blocks);

        assert_eq!(Pdf::new(bytes).unwrap().pages().len(), 2);
        assert_eq!(page_text, "First Second");
    }

    #[test]
    fn preserves_text_with_and_without_soft_page_breaks() {
        for odt in [
            include_bytes!("../../../tests/fixtures/odt/s12-marked.odt").as_slice(),
            include_bytes!("../../../tests/fixtures/odt/s12-unmarked.odt").as_slice(),
        ] {
            let pdf = compose_odt_pdf(odt).unwrap();
            assert_s12_pdf(&pdf);
        }
    }

    fn assert_s12_pdf(pdf: &[u8]) {
        let document = hayro_interpret::hayro_syntax::Pdf::new(pdf.to_vec()).unwrap();
        let page_count = document.pages().len();
        let text = plain_text(&read_pdf(pdf, None).unwrap().blocks);
        assert_eq!(row_numbers(&text), (1..=150).collect::<Vec<_>>());
        assert_eq!(
            crate::writers::pdf_drawn(pdf).image_widths.len(),
            page_count
        );
        assert!(text.contains(&format!("S12 page {page_count}")));
    }

    fn row_numbers(text: &str) -> Vec<u32> {
        text.split("S12 row ")
            .skip(1)
            .map(|tail| tail[..3].parse().unwrap())
            .collect()
    }

    #[test]
    fn rejects_oversized_image_before_decoding() {
        use crate::readers::test_odt::odt_with;

        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend_from_slice(&4000_u32.to_be_bytes());
        png.extend_from_slice(&3000_u32.to_be_bytes());
        let body = r#"<text:p>Image<draw:frame><draw:image xlink:href="Pictures/large.png"/></draw:frame></text:p>"#;
        let odt = odt_with(body, "", &[("Pictures/large.png", &png)]);

        assert_eq!(
            compose_odt_pdf(&odt).err(),
            Some(ReadError::Failed("ODT image pixel limit exceeded".into()))
        );
    }

    #[test]
    fn rejects_excessive_render_output() {
        use crate::readers::test_odt::odt_styled;

        let style = r#"<style:style style:name="NewPage">
          <style:paragraph-properties fo:break-before="page"/>
        </style:style>"#;
        let body = r#"<text:p text:style-name="NewPage">Too many pages</text:p>"#.repeat(129);

        assert_eq!(
            compose_odt_pdf(&odt_styled(style, &body)).err(),
            Some(ReadError::Failed("ODT page limit exceeded".into()))
        );
    }
}
