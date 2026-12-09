import {
  BookOpen,
  Briefcase,
  Camera,
  Code,
  FileText,
  GraduationCap,
  HeartPulse,
  House,
  type LucideIcon,
  Music,
  Plane,
  Receipt,
  Scale,
  Star,
  Users,
  Wallet,
} from 'lucide-react'

// The closed list of icons a project or folder can have (specs/03-workspace.md,
// "Ícones"), by the Lucide name the core keeps. No icon is the default folder.
export const FOLDER_ICONS = {
  'book-open': BookOpen,
  'graduation-cap': GraduationCap,
  briefcase: Briefcase,
  'file-text': FileText,
  scale: Scale,
  receipt: Receipt,
  'heart-pulse': HeartPulse,
  house: House,
  plane: Plane,
  camera: Camera,
  music: Music,
  code: Code,
  star: Star,
  users: Users,
  wallet: Wallet,
} satisfies Record<string, LucideIcon>

export type FolderIconName = keyof typeof FOLDER_ICONS

export const FOLDER_ICON_NAMES = Object.keys(FOLDER_ICONS) as FolderIconName[]

/** Whether `name` is in the list: a name outside it shows as the default folder. */
export function isFolderIcon(name: string | null): name is FolderIconName {
  return name !== null && name in FOLDER_ICONS
}
