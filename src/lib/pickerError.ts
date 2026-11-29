// A system file or folder picker that failed to open. The dialog plugin
// rejects with a bare string, which the UI used to drop: wrapped, it becomes
// an error toast (Design/specs/12-android.md, "Escolha do workspace").
export class PickerError extends Error {}

// Runs a picker, turning its failure into a PickerError.
export async function guardPicker<T>(pick: () => Promise<T>): Promise<T> {
  try {
    return await pick()
  } catch (cause) {
    throw new PickerError(String(cause), { cause })
  }
}
