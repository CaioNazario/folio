// TXT view: the decoded text as is (specs/07-reader.md, "Exibição").
export function TextDisplay({ text }: { text: string }) {
  return <div className="break-words whitespace-pre-wrap">{text}</div>
}
