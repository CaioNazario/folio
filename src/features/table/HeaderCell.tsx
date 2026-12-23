import type { ReactNode } from 'react'
import type { CellStyle } from '@/lib/bindings/CellStyle'
import type { HeaderCellMetadata } from '@/lib/bindings/HeaderCellMetadata'
import { cn } from '@/lib/utils'
import { CellContent } from './CellContent'
import { cellLook, resolveStyle } from './cellLook'
import { ColumnResizer } from './ColumnResizer'
import { CELL } from './GridCell'
import { useCellDisplay } from './useCellDisplay'

type HeaderCellProps = {
  /** Undefined when the column is past the names the file has. */
  name: string | undefined
  named: boolean
  width: number
  rowHeight: number
  scale: number
  metadata: HeaderCellMetadata | null | undefined
  styles: CellStyle[] | undefined
  onResize: (width: number) => void
}

type ShellProps = Pick<HeaderCellProps, 'width' | 'rowHeight' | 'scale' | 'onResize'> & {
  title: string | undefined
  fontSize: number
  className: string
  children: ReactNode
}

function Shell({ width, rowHeight, scale, onResize, title, fontSize, className, children }: ShellProps) {
  const box = { width, height: rowHeight, lineHeight: `${rowHeight}px`, fontSize }
  return (
    <div role="columnheader" title={title} style={box} className={cn(CELL, 'relative bg-surf-2', className)}>
      {children}
      <ColumnResizer width={width} scale={scale} onResize={onResize} />
    </div>
  )
}

// A header cell: styled like a body cell when the file styled it, otherwise
// the plain look of the header.
export function HeaderCell(props: HeaderCellProps) {
  const style = props.metadata ? resolveStyle(props.styles, props.metadata.style) : undefined
  if (props.metadata && style) return <StyledHeaderCell {...props} metadata={props.metadata} style={style} />
  const { name, named, scale } = props
  return (
    <Shell {...props} title={name} fontSize={12 * scale} className={cn('font-sans', named ? 'font-semibold text-tx-1' : 'text-tx-8')}>
      {name ?? ''}
    </Shell>
  )
}

function StyledHeaderCell(props: HeaderCellProps & { metadata: HeaderCellMetadata; style: CellStyle }) {
  const { name, metadata, style, rowHeight, scale } = props
  const cell = { text: name ?? '', kind: metadata.kind, truncated: metadata.truncated, style: metadata.style }
  const display = useCellDisplay(cell, style)
  const look = cellLook(style, metadata.kind, rowHeight, scale)
  return (
    <Shell {...props} title={display.title} fontSize={look.fontSize} className={cn('tabular-nums', look.className)}>
      <CellContent display={display} truncated={metadata.truncated} />
    </Shell>
  )
}
