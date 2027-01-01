import type { LibraryDocument } from '@/lib/bindings/LibraryDocument'
import { useCover } from '../useCover'
import { CoverImage } from './CoverImage'
import { TemplatePage } from './TemplatePage'

const WITH_IMAGE = new Set(['epub', 'pdf', 'png', 'jpeg'])

type Props = {
  document: LibraryDocument
  /** Radius and shadow of the image: each place has its own. */
  imageClassName?: string
  /** False while its place is hidden: the image is not asked for. */
  shown?: boolean
}

function CoverBox({ document, version, hasImage, imageClassName = '', shown = true }: Props & { version: string; hasImage: boolean }) {
  const { id, format, title, section } = document
  const { box, cover } = useCover(id, version, hasImage, shown)
  return (
    <span ref={box} aria-hidden="true" className="flex size-full flex-col justify-end">
      {cover === 'none' && <TemplatePage format={format} title={title} section={section} className={imageClassName} />}
      {typeof cover === 'object' && <CoverImage url={cover.url} book={format === 'epub'} className={imageClassName} />}
    </span>
  )
}

// The preview of a document, the same everywhere (Design/specs/04-home.md,
// "Capa"): it fills the box of who uses it, aligned by the bottom.
export function DocumentCover(props: Props) {
  const { id, size, modifiedAt, format, valid } = props.document
  const hasImage = WITH_IMAGE.has(format) && valid && !props.document.protected
  const version = `${id}:${size}:${modifiedAt}`
  return <CoverBox key={`${version}:${hasImage}`} version={version} hasImage={hasImage} {...props} />
}
