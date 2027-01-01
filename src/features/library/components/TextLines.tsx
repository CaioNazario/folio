// Lines of text of a template, one every 10; the fifth of each group is
// shorter, like the end of a paragraph.
export function TextLines({ y, count }: { y: number; count: number }) {
  return Array.from({ length: count }, (_, index) => (
    <rect
      key={index}
      x="24"
      y={y + index * 10}
      width={index % 5 === 4 ? 90 : 152}
      height="3.4"
      rx="1.7"
      className="fill-cover-line"
    />
  ))
}
