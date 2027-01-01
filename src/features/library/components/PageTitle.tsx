type Props = { lines: string[]; y?: number; step?: number; size?: number; color?: string }

// The title of a template, one SVG text per line.
export function PageTitle({ lines, y = 36, step = 15, size = 12.5, color = 'fill-cover-ink' }: Props) {
  return lines.map((line, index) => (
    <text key={index} x="24" y={y + index * step} fontWeight="700" fontSize={size} className={`font-default-serif ${color}`}>
      {line}
    </text>
  ))
}
