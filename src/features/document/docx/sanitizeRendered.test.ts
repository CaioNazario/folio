import { expect, test } from 'vitest'
import { sanitizeRendered } from './sanitizeRendered'

function clean(html: string): HTMLElement {
  const root = document.createElement('div')
  root.innerHTML = html
  sanitizeRendered(root)
  return root
}

test('active elements are removed with what is inside them', () => {
  const root = clean(
    '<p>ok</p><script>x()</script><iframe src="a"></iframe><object data="a"></object><embed src="a"><form action="a"><input></form><base href="a"><meta http-equiv="refresh" content="0"><link rel="stylesheet" href="a">',
  )

  expect(root.innerHTML).toBe('<p>ok</p>')
})

test('event handler attributes are removed and the rest of the element stays', () => {
  const root = clean('<a href="#x" onclick="x()" title="t">link</a><img src="blob:a" onerror="x()">')

  expect(root.innerHTML).toBe('<a href="#x" title="t">link</a><img src="blob:a">')
})

test('links keep http, https, mailto, anchors and relative paths', () => {
  const hrefs = ['https://a.org/', 'HTTPS://a.org/', 'mailto:ana@a.org', '#marcador', 'Ata.md', '../Ata.md?x=1']
  const root = clean(hrefs.map((href) => `<a href="${href}">l</a>`).join(''))

  expect([...root.querySelectorAll('a')].map((a) => a.getAttribute('href'))).toEqual(hrefs)
})

test('links to other schemes lose their href, however the scheme is disguised', () => {
  const hrefs = ['javascript:alert(1)', ' JavaScript:alert(1)', 'java\nscript:alert(1)', 'file:///etc/passwd', 'data:text/html,x', 'vbscript:x']
  const root = clean(hrefs.map((href) => `<a href="${href.replace('\n', '&#10;')}">l</a>`).join(''))

  expect([...root.querySelectorAll('a')].map((a) => a.hasAttribute('href'))).toEqual(hrefs.map(() => false))
})

test('images keep blob and image data sources but not other schemes', () => {
  const root = clean('<img src="blob:a"><img src="data:image/png;base64,AAAA"><img src="data:text/html,x"><img src="https://a.org/x.png"><img src="javascript:x">')

  expect([...root.querySelectorAll('img')].map((img) => img.getAttribute('src'))).toEqual(['blob:a', 'data:image/png;base64,AAAA', null, 'https://a.org/x.png', null])
})

test('svg links and form targets are checked like any other address', () => {
  const root = clean('<svg><a xlink:href="javascript:x()"><text>t</text></a><use xlink:href="#ok"></use></svg>')

  expect(root.querySelector('a')?.hasAttribute('xlink:href')).toBe(false)
  expect(root.querySelector('use')?.getAttribute('xlink:href')).toBe('#ok')
})

test('style sheets lose imports and urls that are not blob or data', () => {
  const root = clean(
    '<style>@import url("https://a.org/x.css"); .a{background:url(https://a.org/i.png)} .b{background:url("blob:b")} .c{background:url(data:image/png;base64,AA)}</style>',
  )

  const css = root.querySelector('style')?.textContent ?? ''
  expect(css).not.toContain('@import')
  expect(css).not.toContain('a.org')
  expect(css).toContain('url("blob:b")')
  expect(css).toContain('url(data:image/png;base64,AA)')
})

test('style attributes lose urls that are not blob or data', () => {
  const root = clean('<p style="color:red;background:url(https://a.org/i.png)">t</p>')

  expect(root.querySelector('p')?.getAttribute('style')).not.toContain('a.org')
  expect(root.querySelector('p')?.getAttribute('style')).toContain('color:red')
})

test('plain content is left untouched', () => {
  const html = '<section class="docx"><p style="margin:0">Texto <b>forte</b></p><table><tbody><tr><td>1</td></tr></tbody></table></section>'

  expect(clean(html).innerHTML).toBe(html)
})
