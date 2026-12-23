//! Annotations of EPUB books.

use folio_core::annotations::{Annotation, AnnotationColor, AnnotationStyle, NewAnnotation};
use tauri::State;
use uuid::Uuid;

use super::{CommandResult, with_workspace};
use crate::state::AppState;

/// The annotations of the book `id`, in reading order.
#[tauri::command]
pub fn list_annotations(state: State<'_, AppState>, id: Uuid) -> CommandResult<Vec<Annotation>> {
    with_workspace(&state, |workspace| workspace.annotations(id))
}

#[tauri::command]
pub fn add_annotation(
    state: State<'_, AppState>,
    id: Uuid,
    annotation: NewAnnotation,
) -> CommandResult<Annotation> {
    with_workspace(&state, |workspace| workspace.add_annotation(id, annotation))
}

#[tauri::command]
pub fn update_annotation(
    state: State<'_, AppState>,
    annotation_id: Uuid,
    style: AnnotationStyle,
    color: AnnotationColor,
    note: String,
) -> CommandResult<Annotation> {
    with_workspace(&state, |workspace| {
        workspace.update_annotation(annotation_id, style, color, &note)
    })
}

#[tauri::command]
pub fn delete_annotation(state: State<'_, AppState>, annotation_id: Uuid) -> CommandResult<()> {
    with_workspace(&state, |workspace| {
        workspace.delete_annotation(annotation_id)
    })
}
