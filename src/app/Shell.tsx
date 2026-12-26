import { useCallback, useMemo } from 'react'
import { ToastViewport } from '@/components/ui/toast'
import { ProtectedConvertDialog } from '@/features/conversion/components/ProtectedConvertDialog'
import { useConversions } from '@/features/conversion/useConversions'
import { useConvertAction } from '@/features/conversion/useConvertAction'
import { ConvertPickerDialog } from '@/features/conversion/components/ConvertPickerDialog'
import { useHomeConvert } from './useHomeConvert'
import { DocumentView } from '@/features/document/components/DocumentView'
import { PropertiesDialog } from '@/features/document/components/PropertiesDialog'
import { useProperties } from '@/features/document/properties/useProperties'
import type { DocumentRef, FolderRef, TreeView } from '@/features/sidebar/types'
import { useDocument } from '@/features/document/useDocument'
import { useLinkHandler } from '@/features/document/useLinkHandler'
import { useReaderState } from '@/features/document/useReaderState'
import { useWindowFullscreen } from '@/features/document/useWindowFullscreen'
import { Home } from '@/features/home/components/Home'
import { RecentsPage } from '@/features/home/components/RecentsPage'
import { ImportDialog } from '@/features/inbox/components/ImportDialog'
import { InboxArea } from '@/features/inbox/components/InboxArea'
import { inboxCount } from '@/features/inbox/inboxData'
import { useInbox } from '@/features/inbox/useInbox'
import { useImportFlow, useInboxArea } from './useInboxArea'
import { EmptyTrashDialog } from '@/features/trash/components/EmptyTrashDialog'
import { TrashArea } from '@/features/trash/components/TrashArea'
import { NewProjectDialog } from '@/features/projects/components/NewProjectDialog'
import { useNewProject } from '@/features/projects/useNewProject'
import type { ConversionLink } from '@/lib/bindings/ConversionLink'
import type { Document } from '@/lib/bindings/Document'
import { useSidebar } from '@/features/sidebar/useSidebar'
import { useMainView } from './useMainView'
import { useTrashArea } from './useTrashArea'
import { forDocument, useDocumentFiles } from './useDocumentFiles'
import { useFolderMenu } from './useFolderMenu'
import { useCopyShortcut } from './useCopyShortcut'
import type { Drawer } from '@/components/ui/drawer-context'
import { SidebarSlot } from './SidebarSlot'
import { ShellContexts } from './ShellContexts'
import { type SidebarToggle, useSidebarToggle } from './useSidebarToggle'
import { TopBar } from './TopBar'
import { useDrawerLayout } from './useDrawerLayout'
import { useDrawerState } from './useDrawerState'
import { useLeaveFullscreen } from './useLeaveFullscreen'
import { useOpenedFiles } from './useOpenedFiles'
import { RenameFolderDialog } from '@/features/folders/components/RenameFolderDialog'
import { TrashFolderDialog } from '@/features/folders/components/TrashFolderDialog'
import { RenameDocumentDialog } from '@/features/document/components/RenameDocumentDialog'
import { cn } from '@/lib/utils'

const SHELL = 'relative flex h-screen w-full overflow-hidden bg-bg font-sans text-tx-2 android:pr-[env(safe-area-inset-right)] android:pl-[env(safe-area-inset-left)]'
// Room for Android's status and navigation bars, which fullscreen hides: the
// document then takes the whole height (Design/specs/14-fullscreen.md). Above,
// 8px more, so the bar under the status bar breathes (12-android.md).
const SYSTEM_BARS = 'android:pt-[calc(env(safe-area-inset-top)+8px)] android:pb-[env(safe-area-inset-bottom)]'

// A project card of the Home toggles the project in the sidebar; with the
// sidebar out of sight (in the drawer), it opens the project and shows the
// drawer (Design/specs/04-home.md, "Projetos").
// A collapsed desktop sidebar comes back the same way.
function projectOpener(drawer: Drawer, sidebar: SidebarToggle, tree: TreeView) {
  if (drawer.enabled) return (project: FolderRef) => (tree.openFolder(project.path), drawer.show())
  if (!sidebar.open) return (project: FolderRef) => (tree.openFolder(project.path), sidebar.show())
  return tree.toggle
}

// Window shell (Design/specs/02-layout.md): sidebar + main area, with the
// toast over both, centred in the window. The main area shows the open document,
// the inbox, or the Home when neither is open. On Android the sidebar moves
// into a drawer, inside the system bars (Design/specs/12-android.md).
export function Shell() {
  const sidebar = useSidebar()
  const view = useMainView()
  const { openRef, openDocument, openInbox, goHome } = view
  const inbox = useInbox()
  const { reload, reloadRecents } = sidebar
  const trash = useTrashArea(reload, view.trash)
  const events = useMemo(() => ({ onRecorded: reloadRecents, onNotFound: reload }), [reloadRecents, reload])
  const { document, content, retry, submitPassword, password } = useDocument(openRef, events)
  // A document that just came into the workspace (a finished conversion's
  // derivative, a file opened from another app) opens, and the sidebar lists it.
  const openArrived = useCallback(
    ({ id, name }: Document) => {
      openDocument({ id, name })
      reload()
    },
    [openDocument, reload],
  )
  const convert = useConversions(openArrived)
  const conversion = useConvertAction(document, convert)
  const homeConvert = useHomeConvert(convert)
  const reader = useReaderState()
  const { onLink } = useLinkHandler(openRef?.id ?? null, openDocument)
  const properties = useProperties()
  const openLinked = ({ document: linked }: ConversionLink) => {
    properties.close()
    openDocument({ id: linked.id, name: linked.name })
  }
  const importing = useImportFlow(view, reload, sidebar.tree.reveal)
  const newProject = useNewProject(reload)
  const files = useDocumentFiles(view, trash.reloadAll)
  const folders = useFolderMenu(view, trash.reloadAll)
  useCopyShortcut(view.selectedId, files.onCopyFile)
  const drawer = useDrawerState(useDrawerLayout(), view, { on: reader.fullscreen, exit: reader.exitFullscreen })
  const sidebarToggle = useSidebarToggle(reader.fullscreen, drawer, view.visit)
  useLeaveFullscreen(openRef ?? view.inbox?.preview ?? null, reader.exitFullscreen)
  useWindowFullscreen(reader.fullscreen, reader.exitFullscreen)
  useOpenedFiles((arrived) => {
    drawer.close()
    openArrived(arrived)
  })
  const now = new Date()
  const documentMenu = { onRename: files.onRename, onShowInFolder: files.onShowInFolder, onCopyFile: files.onCopyFile, onProperties: ({ id }: DocumentRef) => properties.open(id), onTrash: files.onTrash }
  const actions = { documentMenu, folderMenu: folders.menu, documentDrag: files.drag, onHome: goHome, onImport: importing.pick, onOpenInbox: openInbox, onOpenTrash: view.openTrash, onOpenDocument: openDocument, onTogglePin: sidebar.togglePin }
  const homeActions = { onSeeAllRecents: view.openRecents, onConvert: homeConvert.picker.start, onImport: importing.pick, onNewProject: () => newProject.start(), onOpenDocument: openDocument, onToggleProject: projectOpener(drawer, sidebarToggle, sidebar.tree) }
  const inboxActions = useInboxArea(view, trash.reloadAll)
  const inboxRow = inbox.hidden ? null : { count: inboxCount(inbox.listing), active: view.inbox !== null }
  const homeData = { recents: sidebar.data.recents, projects: sidebar.tree.root.folders }
  let idle = <Home data={homeData} actions={homeActions} now={now} />
  if (view.recents) idle = <RecentsPage now={now} onOpenDocument={openDocument} />
  if (view.trash) idle = <TrashArea items={trash.items} actions={trash.actions} now={now} />
  if (view.inbox) idle = <InboxArea inbox={inbox} preview={view.inbox.preview} reader={reader} actions={inboxActions} now={now} />
  return (
    <ShellContexts drawer={drawer} sidebar={sidebarToggle} fullscreen={reader.fullscreen}>
      <div className={cn(SHELL, !reader.fullscreen && SYSTEM_BARS)}>
      <SidebarSlot fullscreen={reader.fullscreen} toggle={sidebarToggle} data={sidebar.data} tree={sidebar.tree} inbox={inboxRow} trash={trash.row} actions={actions} selectedId={view.selectedId} />
      <main inert={sidebarToggle.overlay} className="relative flex min-w-0 flex-1 flex-col">
        {!document && !view.inbox?.preview && <TopBar inbox={view.inbox !== null} recents={view.recents} trash={view.trash} />}
        {document ? (
          <DocumentView document={document} content={content} reader={reader} actions={{ onCopyFile: forDocument(document, files.onCopyFile), onRename: forDocument(document, files.onRename), onTrash: forDocument(document, files.onTrash), onShowInFolder: forDocument(document, files.onShowInFolder), onConvert: conversion.onConvert, onRetry: retry, onLink, onPassword: submitPassword, onProperties: forDocument(document, ({ id }) => properties.open(id)) }} />
        ) : (
          idle
        )}
        <ProtectedConvertDialog open={conversion.dialogOpen} knownPassword={password} onConfirm={conversion.confirm} onClose={conversion.close} />
        <ConvertPickerDialog picker={homeConvert.picker} onConvert={homeConvert.choose} />
        <ProtectedConvertDialog open={homeConvert.conversion.dialogOpen} knownPassword={null} onConfirm={homeConvert.conversion.confirm} onClose={homeConvert.conversion.close} />
        <PropertiesDialog properties={properties.properties} onClose={properties.close} onOpenDocument={openLinked} />
        <ImportDialog open={importing.asking} onChoose={importing.choose} onClose={importing.close} />
        <NewProjectDialog prompt={newProject} />
        <RenameDocumentDialog prompt={files.rename.prompt} extension={files.rename.extension} />
        <RenameFolderDialog prompt={folders.rename.prompt} />
        <TrashFolderDialog folder={folders.trash.asking} onConfirm={folders.trash.confirm} onClose={folders.trash.close} />
        <EmptyTrashDialog open={trash.actions.asking} onConfirm={trash.actions.empty} onClose={trash.actions.close} />
      </main>
      <ToastViewport />
      </div>
    </ShellContexts>
  )
}
