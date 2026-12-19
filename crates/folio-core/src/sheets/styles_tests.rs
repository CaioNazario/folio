//! The look of the cells of an XLSX (spec 12, "Aparência (XLSX)").

use crate::documents::Format;
use crate::sheets::test_books::{
    CHECKBOX_BAG, Styles, font, number, ods, ods_table, row, sheet, xf, xlsx_with_styles,
};
use crate::sheets::{CellAlign, CellStyle, Grid, Workbook};
use crate::tables::TableLimits;

/// The grid of the first sheet of `bytes`.
pub(super) fn grid_of(bytes: Vec<u8>) -> Grid {
    let mut workbook = Workbook::open(bytes, Format::Xlsx).unwrap();
    workbook.load(1, TableLimits::default()).unwrap()
}

#[test]
fn cell_without_style_has_no_style() {
    let data = row(
        1,
        &[
            number("A1", "1"),
            r#"<c r="B1" s="0"><v>2</v></c>"#.to_string(),
        ],
    );
    let styles = Styles {
        fonts: vec![font(false, false, 10.0)],
        xfs: vec![xf(0, None, None)],
        ..Styles::default()
    };

    let grid = grid_of(xlsx_with_styles(&[sheet("Dados", &data)], &styles));

    let styled: Vec<_> = grid.rows(0, 1).remove(0).iter().map(|c| c.style).collect();
    assert_eq!(styled, [None, None]);
}

/// The style of the cell A1, whose format is the second `<xf>` of `styles`.
fn style_of_a1(styles: &Styles) -> CellStyle {
    style_of(styles, r#"<c r="A1" s="1"><v>1</v></c>"#)
}

/// The style of the cell A1, which is `cell`.
fn style_of(styles: &Styles, cell: &str) -> CellStyle {
    let data = row(1, &[cell.to_string()]);
    let grid = grid_of(xlsx_with_styles(&[sheet("Dados", &data)], styles));
    let a1 = grid.rows(0, 1).remove(0).remove(0);
    let index = a1.style.expect("the cell has a style");
    grid.look().expect("the sheet has a look").styles[index as usize].clone()
}

/// Styles whose second `<xf>` uses the second font, `font`.
pub(super) fn with_font(font: String) -> Styles {
    Styles {
        fonts: vec![crate::sheets::test_books::font(false, false, 10.0), font],
        xfs: vec![xf(0, None, None), xf(1, None, None)],
        ..Styles::default()
    }
}

#[test]
fn bold_font_makes_a_bold_style() {
    let styles = with_font(font(true, false, 10.0));

    let style = style_of_a1(&styles);

    assert_eq!(
        style,
        CellStyle {
            bold: true,
            ..CellStyle::default()
        }
    );
}

#[test]
fn italic_font_makes_an_italic_style() {
    let styles = with_font(font(false, true, 10.0));

    let style = style_of_a1(&styles);

    assert_eq!(
        style,
        CellStyle {
            italic: true,
            ..CellStyle::default()
        }
    );
}

#[test]
fn font_size_is_relative_to_the_default_font() {
    let styles = with_font(font(false, false, 14.0));

    let style = style_of_a1(&styles);

    assert_eq!(
        style,
        CellStyle {
            size: Some(1.4),
            ..CellStyle::default()
        }
    );
}

#[test]
fn horizontal_alignment_is_read_from_the_cell_format() {
    let aligned = |horizontal| Styles {
        fonts: vec![font(false, false, 10.0)],
        xfs: vec![xf(0, None, None), xf(0, Some(horizontal), None)],
        ..Styles::default()
    };
    let align = |horizontal| style_of_a1(&aligned(horizontal)).align;

    assert_eq!(align("left"), Some(CellAlign::Left));
    assert_eq!(align("center"), Some(CellAlign::Center));
    assert_eq!(align("right"), Some(CellAlign::Right));
}

/// A boolean cell A1 of the second `<xf>`, which carries the control 0.
const BOOLEAN_A1: &str = r#"<c r="A1" s="1" t="b"><v>1</v></c>"#;

#[test]
fn cell_with_a_checkbox_control_is_a_checkbox_style() {
    let styles = Styles {
        fonts: vec![font(false, false, 10.0)],
        xfs: vec![xf(0, None, None), xf(0, None, Some(0))],
        bag: Some(CHECKBOX_BAG.to_string()),
        ..Styles::default()
    };

    let style = style_of(&styles, BOOLEAN_A1);

    assert_eq!(
        style,
        CellStyle {
            checkbox: true,
            ..CellStyle::default()
        }
    );
}

#[test]
fn boolean_without_checkbox_control_is_not_a_checkbox() {
    let styles = Styles {
        fonts: vec![font(false, false, 10.0), font(true, false, 10.0)],
        xfs: vec![xf(0, None, None), xf(1, None, None)],
        bag: Some(CHECKBOX_BAG.to_string()),
        ..Styles::default()
    };

    let style = style_of(&styles, BOOLEAN_A1);

    assert!(!style.checkbox);
}

#[test]
fn cells_sharing_a_format_share_one_style() {
    let cells = [("A1", 1), ("B1", 2), ("C1", 3)]
        .map(|(at, format)| format!(r#"<c r="{at}" s="{format}"><v>1</v></c>"#));
    let bold = || xf(1, None, None);
    let styles = Styles {
        fonts: vec![font(false, false, 10.0), font(true, false, 10.0)],
        xfs: vec![xf(0, None, None), bold(), bold(), bold()],
        ..Styles::default()
    };
    let data = row(1, &cells);

    let grid = grid_of(xlsx_with_styles(&[sheet("Dados", &data)], &styles));

    let indexes: Vec<_> = grid.rows(0, 1).remove(0).iter().map(|c| c.style).collect();
    assert_eq!(indexes, [Some(0), Some(0), Some(0)]);
    assert_eq!(grid.look().unwrap().styles.len(), 1);
}

#[test]
fn broken_styles_part_shows_values_without_styles() {
    let deep = format!("{}{}", "<a>".repeat(300), "</a>".repeat(300));
    let broken = [
        "<styleSheet><fonts><font></styleSheet>".to_string(),
        "not xml at all <<".to_string(),
        format!("<styleSheet>{deep}</styleSheet>"),
    ];
    for raw in broken {
        let styles = Styles {
            raw: Some(raw),
            ..Styles::default()
        };
        let data = row(1, &[r#"<c r="A1" s="1"><v>7</v></c>"#.to_string()]);

        let grid = grid_of(xlsx_with_styles(&[sheet("Dados", &data)], &styles));

        let a1 = grid.rows(0, 1).remove(0).remove(0);
        assert_eq!((a1.text.as_str(), a1.style), ("7", None));
        assert_eq!(grid.look(), None);
    }
}

#[test]
fn styles_past_the_limit_are_ignored() {
    let mut xfs = vec![xf(0, None, None), xf(1, None, None)];
    xfs.resize(65_537, xf(0, None, None));
    let styles = Styles {
        fonts: vec![font(false, false, 10.0), font(true, false, 10.0)],
        xfs,
        ..Styles::default()
    };
    let data = row(1, &[r#"<c r="A1" s="1"><v>7</v></c>"#.to_string()]);

    let grid = grid_of(xlsx_with_styles(&[sheet("Dados", &data)], &styles));

    let a1 = grid.rows(0, 1).remove(0).remove(0);
    assert_eq!((a1.text.as_str(), a1.style), ("7", None));
    assert_eq!(grid.look(), None);
}

#[test]
fn ods_cells_have_no_style() {
    let cell =
        r#"<table:table-cell office:value-type="string"><text:p>x</text:p></table:table-cell>"#;
    let table = ods_table(
        "Dados",
        false,
        &format!("<table:table-row>{cell}</table:table-row>"),
    );
    let mut workbook = Workbook::open(ods(&table), Format::Ods).unwrap();

    let grid = workbook.load(1, TableLimits::default()).unwrap();

    assert_eq!(grid.rows(0, 1).remove(0).remove(0).style, None);
    assert_eq!(grid.look(), None);
}

#[test]
fn cell_without_reference_keeps_its_style() {
    let data = r#"<row r="1"><c s="1" t="str"><v>a</v></c><c s="1"><v>2</v></c></row>"#;
    let book = xlsx_with_styles(&[sheet("Dados", data)], &with_font(font(true, false, 10.0)));

    let grid = grid_of(book);

    let row = grid.rows(0, 1).remove(0);
    let styled: Vec<_> = row.iter().map(|cell| cell.style.is_some()).collect();
    assert_eq!(styled, [true, true]);
}

#[test]
fn cell_without_s_takes_the_first_cell_format() {
    let styles = Styles {
        fonts: vec![font(false, false, 10.0)],
        xfs: vec![xf(0, Some("center"), None)],
        ..Styles::default()
    };
    let data = row(1, &[r#"<c r="A1"><v>1</v></c>"#.to_string()]);

    let grid = grid_of(xlsx_with_styles(&[sheet("Dados", &data)], &styles));

    let a1 = grid.rows(0, 1).remove(0).remove(0);
    let look = grid.look().expect("the sheet has a look");
    let style = a1.style.map(|index| look.styles[index as usize].clone());
    assert_eq!(style.and_then(|style| style.align), Some(CellAlign::Center));
}

#[test]
fn invalid_font_sizes_are_ignored() {
    for size in [0.0, -3.0, f32::NAN, f32::INFINITY, 1e30, 410.0] {
        let style = style_of_a1(&with_font(font(true, false, size)));

        assert_eq!(style.size, None, "size {size}");
    }
}

#[test]
fn styles_follow_values_after_self_closing_rows_and_cells() {
    let data = r#"<row/><row><c s="1"/><c s="1"><v>1</v></c></row>"#;
    let book = xlsx_with_styles(&[sheet("Dados", data)], &with_font(font(true, false, 10.0)));

    let grid = grid_of(book);

    let b2 = &grid.rows(0, 2)[1][1];
    assert_eq!((b2.text.as_str(), b2.style), ("1", Some(0)));
    assert!(grid.look().unwrap().styles[0].bold);
}

#[test]
fn styles_are_on_the_cells_where_calamine_puts_the_values() {
    let first = r#"<row><c r="A10" s="1"><v>1</v></c><c s="1"><v>2</v></c></row>"#;
    let second = r#"<row><c s="1"><v>3</v></c></row><row r="4"><c s="1"><v>4</v></c></row>"#;
    let book = xlsx_with_styles(
        &[sheet("Dados", &format!("{first}{second}"))],
        &with_font(font(true, false, 10.0)),
    );

    let grid = grid_of(book);

    let rows = grid.rows(0, 10);
    assert_eq!(rows[0][1].text, "2");
    assert_eq!(rows[1][0].text, "3");
    assert_eq!(rows[9][0].text, "1");
    let valued: Vec<_> = rows
        .iter()
        .flatten()
        .filter(|cell| !cell.text.is_empty())
        .collect();
    assert_eq!(valued.len(), 4);
    assert!(valued.iter().all(|cell| cell.style.is_some()), "{valued:?}");
    let styled = rows.iter().flatten().filter(|cell| cell.style.is_some());
    assert_eq!(styled.count(), 4);
}
