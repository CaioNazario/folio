// Page typography (Design/specs/05-document-view.md, 5.5), applied to the
// elements of the rendered document. Sizes are em of the sheet text, which
// already is times the zoom; the ones in px multiply --zoom themselves. The
// indent of a level stops at a share of the stage, so deep nesting keeps room.
export const PAGE_TYPOGRAPHY = [
  '[&_p]:mt-0 [&_p]:mb-[0.85em]',
  '[&_h1]:mt-[1.1em] [&>:is(h1,h2,h3,h4,h5,h6):first-child]:mt-0 [&_h1]:mb-[0.3em] [&_h1]:text-[1.65em] [&_h1]:leading-[1.25] [&_h1]:font-bold',
  '[&_:is(h2,h3,h4,h5,h6)]:mt-[1.4em] [&_:is(h2,h3,h4,h5,h6)]:mb-[0.4em] [&_:is(h2,h3,h4,h5,h6)]:text-[1.18em] [&_:is(h2,h3,h4,h5,h6)]:font-bold',
  '[&_:is(ul,ol)]:mt-0 [&_:is(ul,ol)]:mb-[0.85em] [&_:is(ul,ol)]:pl-[min(1.4em,5cqw)] [&_li>:is(ul,ol)]:mb-0 [&_ul]:list-disc [&_ol]:list-decimal [&_li]:marker:text-paper-mut [&_li]:marker:text-[min(1em,5cqw)]',
  '[&_blockquote]:mx-0 [&_blockquote]:mt-0 [&_blockquote]:mb-[0.85em] [&_blockquote]:border-l-2 [&_blockquote]:border-paper-rule [&_blockquote]:pl-[min(1em,5cqw)] [&_blockquote]:text-paper-mut [&_blockquote]:italic',
  '[&_hr]:mt-[1em] [&_hr]:mb-[1.3em] [&_hr]:h-px [&_hr]:border-none [&_hr]:bg-paper-rule',
  '[&_:not(pre)>code]:rounded-4 [&_:not(pre)>code]:bg-paper-alt [&_:not(pre)>code]:px-[0.3em] [&_:not(pre)>code]:py-[0.1em]',
  '[&_code]:font-mono [&_code]:text-[0.9em] [&_pre_code]:text-[1em] [&_pre]:mb-[0.85em] [&_pre]:overflow-x-auto [&_pre]:rounded-7 [&_pre]:bg-paper-alt [&_pre]:p-[1em] [&_pre]:text-[0.86em]',
  // A table wider than the sheet scrolls in itself: a block as wide as its cells.
  '[&_table]:mb-[1em] [&_table]:block [&_table]:w-max [&_table]:max-w-full [&_table]:overflow-x-auto [&_table]:border-collapse',
  '[&_:is(td,th)]:min-w-[calc(80px*var(--zoom))] [&_:is(td,th)]:border [&_:is(td,th)]:border-paper-rule [&_:is(td,th)]:px-[calc(12px*var(--zoom))] [&_:is(td,th)]:py-[calc(6px*var(--zoom))] [&_th]:bg-paper-alt',
  '[&_a]:text-paper-tx [&_a]:underline [&_img]:max-w-full',
].join(' ')
