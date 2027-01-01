import { describe, expect, it } from 'vitest'
import { titleLines } from './titleLines'

const upTo = (length: number) => (text: string) => Array.from(text).length <= length

describe('titleLines', () => {
  it('breaks a title between words', () => {
    expect(titleLines('Ata da  reunião geral', upTo(10), 3)).toEqual(['Ata da', 'reunião', 'geral'])
  })

  it('ends the last line with an ellipsis when the title goes on', () => {
    expect(titleLines('um dois tres quatro cinco', upTo(8), 2)).toEqual(['um dois', 'tres qu…'])
  })

  it('breaks a word longer than the line', () => {
    expect(titleLines('abcdefghij', upTo(4), 3)).toEqual(['abcd', 'efgh', 'ij'])
  })

  it('never cuts a letter from its decomposed accent', () => {
    const title = 'cafe\u0301s'
    // Four code units fit: "cafe" would leave the accent behind.
    expect(titleLines(title, (text) => text.length <= 4, 2)).toEqual(['caf', 'e\u0301s'])
    expect(titleLines(title, (text) => text.length <= 5, 1)).toEqual(['caf…'])
  })

  it('keeps the start of the text on a single line', () => {
    expect(titleLines('## Consistência', upTo(8), 1)).toEqual(['## Cons…'])
  })
})
