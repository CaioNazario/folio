import { invoke } from '@tauri-apps/api/core'
import type { RelativePath } from '@/lib/bindings/RelativePath'

// Operations on projects and folders (specs/03-workspace.md).
export function createProject(name: string): Promise<RelativePath> {
  return invoke<RelativePath>('create_project', { name })
}
