// The app tells of the place it left the area in at once, with whether it did
// move it: a scroll it made is not taken for the reader scrolling fast.
type Told = { moved: boolean }

export const tellPlaced = (area: Element, moved: boolean) => area.dispatchEvent(new CustomEvent<Told>('scroll', { detail: { moved } }))

/** True for what `tellPlaced` sends, false for the scroll of the browser. */
export const wasTold = (event: unknown): event is CustomEvent<Told> => event instanceof CustomEvent && typeof event.detail?.moved === 'boolean'

export const wasPlaced = (event: unknown) => wasTold(event) && event.detail.moved
