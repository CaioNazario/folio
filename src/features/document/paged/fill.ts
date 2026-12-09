// Whether a page fills the stage edge to edge: in Android's drawer layout,
// 100% is the page as wide as the stage, with no gutter, border or margin
// (Design/specs/12-android.md, "Visualização de documento"). The shell marks
// that layout on the root, as the styles' `drawer:` variant reads it.
export const fillsStage = () => document.documentElement.dataset.layout === 'drawer'
