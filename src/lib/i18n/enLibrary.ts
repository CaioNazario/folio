import type { ptLibrary } from './ptLibrary'

export const enLibrary: typeof ptLibrary = {
  all: 'All documents',
  continueReading: 'Continue reading',
  noAuthor: 'No author',
  loading: 'Loading documents…',
  empty: 'No documents yet. Import one to get started.',
  loadFailed: 'Could not list the documents.',
  moreActions: 'More actions for {{name}}',
  sortBy: 'Sort by',
  sortedBy: 'Sort by: {{order}}',
  sort: { recents: 'Recent', title: 'Title', author: 'Author', year: 'Year' },
  showAsList: 'View as list',
  showAsGrid: 'View as grid',
}
