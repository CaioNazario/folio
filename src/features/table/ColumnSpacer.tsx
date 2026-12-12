// The room of the columns left out of the DOM on one side of a row, so the
// ones that exist keep their place without any transform: the text selection
// of a row stays natural.
export function ColumnSpacer({ width }: { width: number }) {
  return <div aria-hidden="true" className="shrink-0" style={{ width }} />;
}
