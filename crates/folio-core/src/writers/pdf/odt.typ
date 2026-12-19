// ODT content arrives as data from the reader. Never evaluate document strings.
#let doc = sys.inputs
#let (top-margin, right-margin, bottom-margin, left-margin) = doc.margins.map(n => n * 1pt)
#let body-width = doc.width * 1pt - left-margin - right-margin
#set text(font: "Libertinus Serif", size: 11pt, hyphenate: false, top-edge: "ascender", bottom-edge: "descender")
#set block(above: 0pt, below: 0pt)

#let draw-line(points) = {
  let (start, end) = points
  place(top + left, dx: start.at(0) * 1pt, dy: start.at(1) * 1pt, line(
    end: ((end.at(0) - start.at(0)) * 1pt, (end.at(1) - start.at(1)) * 1pt),
    stroke: 0.2mm,
  ))
}

#let page-area(area, number, y) = {
  if area == none { return }
  place(top + left, dx: left-margin, dy: y, block(width: body-width, {
    for figure in area.images {
      let (x, y) = figure.offset
      let width = if figure.width == none { auto } else { figure.width * 1pt }
      let height = if figure.height == none { auto } else { figure.height * 1pt }
      place(top + left, dx: x * 1pt, dy: y * 1pt,
        image(figure.bytes, width: width, height: height, alt: figure.alt))
    }
    for points in area.lines { draw-line(points) }
    for row in area.text {
      block(row.map(part => text(if part == none { str(number) } else { part })).join())
    }
  }))
}

#let background = context {
  let number = counter(page).get().first()
  let header = if number == 1 and doc.first-header != none { doc.first-header } else { doc.header }
  let footer = if number == 1 and doc.first-footer != none { doc.first-footer } else { doc.footer }
  page-area(header, number, top-margin)
  page-area(footer, number, doc.height * 1pt - bottom-margin - calc.max(doc.footer-height * 1pt, 11pt))
}

#set page(
  width: doc.width * 1pt, height: doc.height * 1pt,
  margin: (
    top: top-margin + doc.header-height * 1pt, right: right-margin,
    bottom: bottom-margin + doc.footer-height * 1pt, left: left-margin,
  ),
  background: background,
)

#let content-of(run) = {
  if run.kind == "line" { return linebreak() }
  if run.kind == "tab" { return h(1em) }
  let face = run.face
  let fonts = if face.family == none { ("Libertinus Serif",) } else { (face.family, "Libertinus Serif") }
  let content = text(
    font: fonts, size: face.size * 1pt, weight: if face.bold { "bold" } else { "regular" },
    style: if face.italic { "italic" } else { "normal" },
    fill: if face.color == none { black } else { rgb(face.color) }, run.text,
  )
  if face.background != none { content = highlight(fill: rgb(face.background), content) }
  if face.underline { content = underline(content) }
  if face.strike { content = strike(content) }
  if face.position == "super" { content = super(content) }
  if face.position == "sub" { content = sub(content) }
  if run.link != none { content = link(run.link, content) }
  content
}

#let length(amount, reference, default: 0pt) = {
  if amount == none { default } else { amount.at(0) * 1pt + amount.at(1) * reference }
}

// Single spacing is the natural height of the font (the line box spans its
// ascender to its descender): a ratio multiplies it, points fix the distance
// between baselines.
#let paragraph-lines(paragraph) = context {
  let faces = paragraph.runs.filter(run => run.kind == "text").map(run => run.face)
  let size = if faces.len() == 0 { 11pt } else { faces.first().size * 1pt }
  let natural = measure(text(size: size, "Hg")).height
  let leading = if paragraph.line-height == none { 0pt } else {
    let (points, ratio) = paragraph.line-height
    if ratio == 0 { points * 1pt - natural } else { (ratio - 1) * natural }
  }
  set par(leading: calc.max(0pt, leading))
  par(paragraph.runs.map(content-of).join())
}

#let body-of(paragraph) = {
  let (indent-left, indent-right, indent-first) = paragraph.indents.map(n => length(n, body-width))
  let (above, below) = paragraph.spacing.map(n => length(n, 11pt))
  let alignment = (left: left, center: center, right: right, justify: left).at(paragraph.alignment)
  if paragraph.runs.len() == 0 {
    context v(measure(text("Hg")).height + above + below)
  } else {
    block(width: 100%, above: above, below: below, inset: (left: indent-left, right: indent-right),
      align(alignment, {
        set par(justify: paragraph.alignment == "justify", first-line-indent: (amount: indent-first, all: true))
        paragraph-lines(paragraph)
      }),
    )
  }
}

#let table-columns(widths) = {
  let total = widths.sum(default: 0)
  if total == 0 { return widths.len() }
  if total > body-width / 1pt { return widths.map(w => w / total * 1fr) }
  widths.map(w => w * 1pt)
}

#let blocks-of(blocks) = {
  let cell-of(cell) = table.cell(
    colspan: cell.colspan, rowspan: cell.rowspan,
    stroke: if cell.bordered { 0.5pt + black } else { none },
    blocks-of(cell.blocks),
  )
  for block in blocks {
    if block.kind == "table" {
      table(columns: table-columns(block.columns), inset: 3pt, stroke: none, ..block.cells.map(cell-of))
    } else if block.kind == "list" {
      let items = block.items.map(item => blocks-of(item))
      if block.ordered { enum(..items) } else { list(..items) }
    } else if block.kind == "image" {
      // Never wider than the space it is in: the height follows the width.
      layout(size => {
        let width = calc.min(block.width * 1pt, size.width)
        image(block.bytes, width: width, height: block.height * 1pt * (width / (block.width * 1pt)), alt: block.alt)
      })
    } else {
      body-of(block)
    }
  }
}

#for (index, block) in doc.body.enumerate() {
  if block.break-before { pagebreak(weak: true) }
  if index == 0 { for points in doc.body-lines { draw-line(points) } }
  blocks-of((block,))
}
