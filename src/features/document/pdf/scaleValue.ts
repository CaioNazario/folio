// The pdf.js scale value of 100%: the whole page in fullscreen, the stage
// width otherwise (Design/specs/14-fullscreen.md, "Página inteira").
export function baseScaleValue(wholePage: boolean): string {
  return wholePage ? 'page-fit' : 'page-width'
}
