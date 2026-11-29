import { beforeEach, expect, test, vi } from 'vitest'
import { blobUrlsIn, revokeBlobUrls } from './blobUrls'

// jsdom has no URL.revokeObjectURL.
const revoke = vi.fn()
beforeEach(() => {
  revoke.mockClear()
  Object.assign(URL, { revokeObjectURL: revoke })
})

// What docx-preview leaves in its host: images, embedded fonts and list
// bullets, the last ones in an inline style that innerHTML escapes.
function renderedDocx(): HTMLElement {
  const host = document.createElement('div')
  host.innerHTML = `
    <style>@font-face { font-family: Body; src: url(blob:http://localhost/font); }
      .bullet { background-image: url("blob:http://localhost/bullet"); }</style>
    <section><img src="blob:http://localhost/photo"><img src="blob:http://localhost/photo"></section>`
  host.querySelector('section')?.setAttribute('style', 'background: url("blob:http://localhost/back")')
  return host
}

test('finds every blob url of the rendered docx once', () => {
  const urls = blobUrlsIn(renderedDocx())

  expect(urls.sort()).toEqual(
    ['back', 'bullet', 'font', 'photo'].map((name) => `blob:http://localhost/${name}`),
  )
})

test('revokes every blob url of the rendered docx', () => {
  revokeBlobUrls(renderedDocx())

  expect(revoke.mock.calls.map(([url]) => url).sort()).toEqual(
    ['back', 'bullet', 'font', 'photo'].map((name) => `blob:http://localhost/${name}`),
  )
})

test('revokes nothing when the docx has no blob url', () => {
  const host = document.createElement('div')
  host.innerHTML = '<p>Texto</p><img src="data:image/png;base64,AAAA">'

  revokeBlobUrls(host)

  expect(revoke).not.toHaveBeenCalled()
})
