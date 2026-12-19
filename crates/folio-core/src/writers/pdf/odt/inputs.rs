use typst::foundations::{Array, Bytes, Dict, IntoValue, Value};

use crate::model::Block;
use crate::readers::{
    OdtFramePlacement, OdtLine, OdtPageArea, OdtPageMaster, OdtPageText, OdtPagedSource,
    ParagraphAlignment, ParagraphLength, VisualBlock, VisualCell, VisualContent, VisualFace,
    VisualList, VisualParagraph, VisualRun, VisualTable,
};

pub(super) fn of(source: &OdtPagedSource) -> Dict {
    let mut inputs = page(source.master.as_ref());
    inputs.insert("body".into(), body(&source.blocks).into_value());
    inputs
}

pub(super) fn dictionary(fields: impl IntoIterator<Item = (&'static str, Value)>) -> Dict {
    fields
        .into_iter()
        .map(|(name, value)| (name.into(), value))
        .collect()
}

fn page(master: Option<&OdtPageMaster>) -> Dict {
    let geometry = master.map(|master| master.geometry).unwrap_or_default();
    let mut inputs = dictionary([
        ("width", geometry.width.into_value()),
        ("height", geometry.height.into_value()),
        ("margins", array(geometry.margins).into_value()),
        ("header-height", geometry.header.into_value()),
        ("footer-height", geometry.footer.into_value()),
    ]);
    inputs.extend(resources(master));
    inputs
}

fn resources(master: Option<&OdtPageMaster>) -> Dict {
    let area_input = |pick: fn(&OdtPageMaster) -> Option<&OdtPageArea>| {
        master.and_then(pick).map(area).into_value()
    };
    let body_lines = master
        .map(|master| lines(&master.body_lines))
        .unwrap_or_default();
    dictionary([
        ("header", area_input(|master| Some(&master.header))),
        ("footer", area_input(|master| Some(&master.footer))),
        (
            "first-header",
            area_input(|master| master.first_header.as_ref()),
        ),
        (
            "first-footer",
            area_input(|master| master.first_footer.as_ref()),
        ),
        ("body-lines", body_lines.into_value()),
    ])
}

fn array<const N: usize>(values: [f64; N]) -> Array {
    values.into_iter().map(IntoValue::into_value).collect()
}

fn area(area: &OdtPageArea) -> Value {
    dictionary([
        (
            "text",
            area.text
                .iter()
                .map(|row| page_text(row))
                .collect::<Array>()
                .into_value(),
        ),
        ("images", images(area).into_value()),
        ("lines", lines(&area.lines).into_value()),
    ])
    .into_value()
}

fn page_text(row: &[OdtPageText]) -> Value {
    row.iter()
        .map(|run| match run {
            OdtPageText::Text(text) => text.as_str().into_value(),
            OdtPageText::PageNumber => Value::None,
        })
        .collect::<Array>()
        .into_value()
}

fn images(area: &OdtPageArea) -> Array {
    area.blocks
        .iter()
        .filter(|block| matches!(block, Block::Image { .. }))
        .zip(&area.frames)
        .filter_map(|(block, frame)| placed_image(block, frame))
        .collect()
}

fn placed_image(block: &Block, frame: &OdtFramePlacement) -> Option<Value> {
    let Block::Image { bytes, alt, .. } = block else {
        return None;
    };
    Some(
        dictionary([
            ("bytes", Bytes::new(bytes.clone()).into_value()),
            ("alt", alt.as_str().into_value()),
            ("offset", array(frame.offset).into_value()),
            ("width", frame.size[0].into_value()),
            ("height", frame.size[1].into_value()),
        ])
        .into_value(),
    )
}

fn lines(lines: &[OdtLine]) -> Array {
    lines
        .iter()
        .map(|line| {
            line.endpoints
                .into_iter()
                .map(|point| array(point).into_value())
                .collect::<Array>()
                .into_value()
        })
        .collect()
}

fn body(blocks: &[VisualBlock]) -> Array {
    let mut previous_break = false;
    blocks
        .iter()
        .enumerate()
        .map(|(index, block)| {
            let break_before = index != 0 && (previous_break || starts_page(block));
            previous_break = ends_page(block);
            block_input(block, break_before)
        })
        .collect()
}

fn starts_page(block: &VisualBlock) -> bool {
    matches!(block, VisualBlock::Paragraph(paragraph) if paragraph.page_breaks.0)
}

fn ends_page(block: &VisualBlock) -> bool {
    matches!(block, VisualBlock::Paragraph(paragraph) if paragraph.page_breaks.1)
}

fn block_input(block: &VisualBlock, break_before: bool) -> Value {
    match block {
        VisualBlock::Paragraph(paragraph) => paragraph_input(paragraph, break_before),
        VisualBlock::List(list) => list_input(list, break_before),
        VisualBlock::Table(table) => table_input(table, break_before),
        VisualBlock::Image(image) => super::body_image::image_input(image, break_before),
    }
}

fn table_input(table: &VisualTable, break_before: bool) -> Value {
    let cells = table.rows.iter().flatten();
    let cells: Array = cells.map(cell_input).collect();
    dictionary([
        ("kind", "table".into_value()),
        ("break-before", break_before.into_value()),
        ("columns", column_widths(&table.columns).into_value()),
        ("cells", cells.into_value()),
    ])
    .into_value()
}

/// The column widths in points, a column without one as wide as the
/// average of the others (all alike when none has a width).
fn column_widths(columns: &[Option<f32>]) -> Array {
    let known: Vec<f64> = columns.iter().flatten().map(|w| f64::from(*w)).collect();
    let average = known.iter().sum::<f64>() / known.len().max(1) as f64;
    let width = |column: &Option<f32>| column.map_or(average, f64::from);
    columns.iter().map(|c| width(c).into_value()).collect()
}

fn cell_input(cell: &VisualCell) -> Value {
    dictionary([
        ("blocks", body(&cell.blocks).into_value()),
        ("colspan", i64::from(cell.column_span).into_value()),
        ("rowspan", i64::from(cell.row_span).into_value()),
        ("bordered", cell.bordered.into_value()),
    ])
    .into_value()
}

fn list_input(list: &VisualList, break_before: bool) -> Value {
    let items: Array = list
        .items
        .iter()
        .map(|item| body(item).into_value())
        .collect();
    dictionary([
        ("kind", "list".into_value()),
        ("break-before", break_before.into_value()),
        ("ordered", list.ordered.into_value()),
        ("items", items.into_value()),
    ])
    .into_value()
}

fn paragraph_input(paragraph: &VisualParagraph, break_before: bool) -> Value {
    let style = &paragraph.properties;
    let runs: Array = paragraph.runs.iter().map(run).collect();
    let indents: Array = style.indents.into_iter().map(length).collect();
    let spacing: Array = style.spacing.into_iter().map(length).collect();
    let tabs = tab_positions(style);
    dictionary([
        ("kind", "paragraph".into_value()),
        ("break-before", break_before.into_value()),
        ("runs", runs.into_value()),
        ("alignment", alignment(style.alignment).into_value()),
        ("line-height", length(style.line_height)),
        ("indents", indents.into_value()),
        ("spacing", spacing.into_value()),
        ("tabs", tabs.into_value()),
        (
            "tab-distance",
            style.tab_distance.unwrap_or(36.0).into_value(),
        ),
    ])
    .into_value()
}

fn tab_positions(style: &crate::readers::ParagraphStyle) -> Array {
    style
        .tab_stops
        .iter()
        .map(|stop| stop.position.into_value())
        .collect()
}

fn alignment(value: Option<ParagraphAlignment>) -> &'static str {
    match value {
        Some(ParagraphAlignment::Center) => "center",
        Some(ParagraphAlignment::End | ParagraphAlignment::Right) => "right",
        Some(ParagraphAlignment::Justify) => "justify",
        _ => "left",
    }
}

fn length(value: Option<ParagraphLength>) -> Value {
    match value {
        Some(ParagraphLength::Points(points)) => array([points, 0.0]).into_value(),
        Some(ParagraphLength::Ratio(ratio)) => array([0.0, ratio]).into_value(),
        None => Value::None,
    }
}

fn run(run: &VisualRun) -> Value {
    let (kind, text) = match &run.content {
        VisualContent::Text(text) => ("text", text.clone()),
        VisualContent::Spaces(count) => ("text", " ".repeat(*count)),
        VisualContent::Tab => ("tab", String::new()),
        VisualContent::LineBreak => ("line", String::new()),
    };
    let link = run
        .link
        .as_deref()
        .filter(|target| is_external_link(target));
    dictionary([
        ("kind", kind.into_value()),
        ("text", text.into_value()),
        ("face", face(&run.face)),
        ("link", link.into_value()),
    ])
    .into_value()
}

fn is_external_link(target: &str) -> bool {
    url::Url::parse(target).is_ok_and(|url| matches!(url.scheme(), "http" | "https" | "mailto"))
}

fn face(face: &VisualFace) -> Value {
    let size = face
        .size
        .map_or(11.0, |size| f64::from(size).clamp(1.0, 288.0));
    let position = face
        .position
        .as_deref()
        .and_then(|value| value.split_whitespace().next());
    dictionary([
        ("size", size.into_value()),
        ("family", face.family.as_deref().into_value()),
        ("bold", face.bold.into_value()),
        ("italic", face.italic.into_value()),
        ("color", color(face.color)),
        ("background", color(face.background)),
        ("underline", face.underline.into_value()),
        ("strike", face.strike.into_value()),
        ("position", position.into_value()),
    ])
    .into_value()
}

fn color(rgb: Option<[u8; 3]>) -> Value {
    rgb.map(|[red, green, blue]| format!("#{red:02x}{green:02x}{blue:02x}"))
        .into_value()
}
