use crate::recovery::{RecoveryNotice, RecoveryState};

/// Der Hinweis auf einen Neuaufbau der Anzeige, genau einmal; danach `None`.
#[tauri::command]
pub fn recovery_take_notice(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, RecoveryState>,
) -> Option<RecoveryNotice> {
    state.take_notice(&window)
}
