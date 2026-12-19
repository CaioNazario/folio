from pathlib import Path
from struct import pack
from zipfile import ZipFile, ZIP_DEFLATED, ZIP_STORED
from zlib import compress, crc32
import sys

out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
mimetype = 'application/vnd.oasis.opendocument.text'
namespaces = ' '.join(f'xmlns:{name}="{uri}"' for name, uri in {
    **{ns: f'urn:oasis:names:tc:opendocument:xmlns:{ns}:1.0' for ns in
       ['office', 'style', 'text', 'draw', 'svg', 'manifest', 'fo']},
    'svg': 'urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0',
    'draw': 'urn:oasis:names:tc:opendocument:xmlns:drawing:1.0',
    'fo': 'urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0',
    'xlink': 'http://www.w3.org/1999/xlink',
}.items())

def xml(kind, body):
    return f'<?xml version="1.0" encoding="UTF-8"?><office:{kind} {namespaces} office:version="1.3">{body}</office:{kind}>'

def chunk(kind, data):
    return pack('!I', len(data)) + kind + data + pack('!I', crc32(kind + data))

rows = []
for y in range(32):
    row = bytearray(b'\0')
    for x in range(96):
        row.extend((20, 75, 124) if (x // 8 + y // 8) % 2 else (235, 179, 54))
    rows.append(row)
logo = (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', pack('!IIBBBBB', 96, 32, 8, 2, 0, 0, 0))
        + chunk(b'IDAT', compress(b''.join(rows))) + chunk(b'IEND', b''))
(out / 'logo.png').write_bytes(logo)
manifest = f'''<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest {namespaces} manifest:version="1.3">
<manifest:file-entry manifest:full-path="/" manifest:media-type="{mimetype}" />
<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml" />
<manifest:file-entry manifest:full-path="styles.xml" manifest:media-type="text/xml" />
<manifest:file-entry manifest:full-path="Pictures/logo.png" manifest:media-type="image/png" />
</manifest:manifest>'''
styles = xml('document-styles', '''
<office:styles>
  <style:default-style style:family="paragraph">
    <style:paragraph-properties fo:margin-top="0cm" fo:margin-bottom="0cm" fo:line-height="6mm" fo:orphans="1" fo:widows="1">
      <style:tab-stops><style:tab-stop style:position="3cm"/></style:tab-stops>
    </style:paragraph-properties>
    <style:text-properties fo:font-family="Liberation Serif" fo:font-size="11pt"/>
  </style:default-style>
  <style:style style:name="Emphasis" style:family="text"><style:text-properties fo:font-style="italic" fo:font-weight="bold" fo:color="#144b7c"/></style:style>
  <style:style style:name="Logo" style:family="graphic">
    <style:graphic-properties style:vertical-pos="from-top" style:vertical-rel="paragraph" style:horizontal-pos="from-left" style:horizontal-rel="paragraph" style:wrap="run-through"/>
  </style:style>
  <style:style style:name="Rule" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.02cm" svg:stroke-color="#144b7c"/></style:style>
  <text:list-style style:name="Numbers">
    <text:list-level-style-number text:level="1" style:num-format="1" style:num-suffix=".">
      <style:list-level-properties text:space-before="0.5cm" text:min-label-width="0.5cm"/>
    </text:list-level-style-number>
  </text:list-style>
</office:styles>
<office:automatic-styles>
  <style:page-layout style:name="A4">
    <style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm" style:print-orientation="portrait"
        fo:margin-top="2cm" fo:margin-bottom="2cm" fo:margin-left="2cm" fo:margin-right="2cm"/>
    <style:header-style><style:header-footer-properties fo:min-height="1.1cm" fo:margin-bottom="0.4cm"/></style:header-style>
    <style:footer-style><style:header-footer-properties fo:min-height="0.6cm" fo:margin-top="0.3cm"/></style:footer-style>
  </style:page-layout>
</office:automatic-styles>
<office:master-styles>
  <style:master-page style:name="Unused" style:page-layout-name="A4"><style:header><text:p>UNUSED MASTER</text:p></style:header></style:master-page>
  <style:master-page style:name="Report" style:page-layout-name="A4" style:next-style-name="Report">
    <style:header><text:p> <draw:frame draw:style-name="Logo" draw:name="Logo" text:anchor-type="paragraph" svg:x="0cm" svg:y="-0.20cm" svg:width="3cm" svg:height="1cm"><draw:image xlink:href="Pictures/logo.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/><svg:title>Synthetic checkerboard logo</svg:title></draw:frame></text:p></style:header>
    <style:footer><text:p>S12 page <text:page-number text:select-page="current">1</text:page-number></text:p></style:footer>
  </style:master-page>
</office:master-styles>''')

def lines(first, last, marks):
    return '<text:line-break/>'.join(
        ('<text:soft-page-break/>' if i in marks else '') + f'S12 row {i:03d}'
        for i in range(first, last + 1)
    )

def document(marks):
    return xml('document-content', f'''
<office:automatic-styles>
  <style:style style:name="Start" style:family="paragraph" style:master-page-name="Report"/>
  <style:style style:name="Center" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>
</office:automatic-styles>
<office:body><office:text>
  <text:p text:style-name="Start">Synthetic ODT S12<draw:line draw:style-name="Rule" text:anchor-type="paragraph" svg:x1="7cm" svg:y1="0.3cm" svg:x2="12cm" svg:y2="0.3cm"/></text:p>
  <text:p text:style-name="Center">Normal <text:span text:style-name="Emphasis">mixed styling</text:span></text:p>
  <text:p/>
  <text:p>Left<text:tab/>Right <text:a xlink:href="https://example.org/folio-s12" xlink:type="simple">S12 link</text:a></text:p>
  <text:p>{lines(1, 50, marks)}</text:p>
  <text:list text:style-name="Numbers">
    <text:list-item><text:p>{lines(51, 100, marks)}</text:p></text:list-item>
    <text:list-item><text:p>{lines(101, 144, marks)}</text:p></text:list-item>
  </text:list>
  <text:p>{lines(145, 150, marks)}</text:p>
</office:text></office:body>''')

def write(name, marks):
    with ZipFile(out / name, 'w', ZIP_DEFLATED) as odt:
        odt.writestr('mimetype', mimetype, ZIP_STORED)
        odt.writestr('content.xml', document(marks))
        odt.writestr('styles.xml', styles)
        odt.writestr('Pictures/logo.png', logo)
        odt.writestr('META-INF/manifest.xml', manifest)

write('s12-unmarked.odt', set())
write('s12-marked.odt', {36, 75, 114})
