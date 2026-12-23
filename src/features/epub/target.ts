/** Where a chapter opens (Design/specs/17-epub.md): a fraction read, an anchor, or its last page. */
export type Target = { kind: 'fraction'; fraction: number } | { kind: 'anchor'; id: string } | { kind: 'end' } | { kind: 'offset'; offset: number }

export const START: Target = { kind: 'fraction', fraction: 0 }
