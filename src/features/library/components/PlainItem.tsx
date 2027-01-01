// What stands for a document in a fast scroll (Design/specs/04-home.md): the
// outline of the cover and of the lines of text, still.
const LINE = 'block h-2 rounded-full bg-surf-3'

export function PlainGridItem() {
  return (
    <>
      <span className="mb-2.5 block aspect-2/3 rounded-sm border border-line-3 bg-surf-1" />
      {/* As tall as the title and the two lines of a whole item, each bar on the
          middle of a line. Flex, so that no margin joins the cover's. */}
      <span className="flex h-[57.4px] flex-col">
        <span className={`${LINE} mt-1.5 w-4/5`} />
        <span className={`${LINE} mt-3 w-1/2`} />
      </span>
    </>
  )
}

export function PlainListItem() {
  return (
    <div className="flex h-[71px] items-center gap-3.5 border-t border-line-3 px-1">
      {/* The column of the cover of a whole row. */}
      <span className="block w-[42px] shrink-0">
        <span className="block h-[54px] w-9 rounded-sm border border-line-3 bg-surf-1" />
      </span>
      <span className="min-w-0 flex-1">
        <span className={`${LINE} mb-2.5 w-2/5`} />
        <span className={`${LINE} w-1/4`} />
      </span>
    </div>
  )
}
