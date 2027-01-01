import { CoverPage, type PageProps } from './CoverPage'

const ROWS = Array.from({ length: 12 }, (_, row) => row)
const COLUMNS = [0, 1, 2, 3]

function Row({ row }: { row: number }) {
  return (
    <>
      <path d={`M0 ${44 + row * 20}H200`} className="stroke-cover-grid" />
      {COLUMNS.map((column) => (
        <rect
          key={column}
          x={10 + column * 48}
          y={32 + row * 20}
          width={column ? 24 : 32}
          height="4"
          rx="2"
          className={row ? 'fill-cover-cell' : 'fill-cover-ink'}
        />
      ))}
    </>
  )
}

// XLSX, CSV and ODS: a grid under a band of the color of the format.
export function SpreadsheetPage({ className, band }: PageProps & { band: string }) {
  return (
    <CoverPage className={className}>
      <rect width="200" height="24" className={band} />
      {ROWS.map((row) => (
        <Row key={row} row={row} />
      ))}
      {[50, 98, 146].map((x) => (
        <path key={x} d={`M${x} 24V283`} className="stroke-cover-grid" />
      ))}
    </CoverPage>
  )
}
