use crate::diagnostics;

/// Die Oberfläche meldet einen Zeitgeber, der um `millis` zu spät kam.
#[tauri::command]
pub async fn diagnostics_ui_stall(millis: u32, focused: bool) {
    let foreground = if focused { "ja" } else { "nein" };
    diagnostics::log(
        "oberflaeche",
        &format!("Anzeige stand {millis} ms (Fenster im Vordergrund: {foreground})"),
    );
}

/// Die Oberfläche meldet einen langsamen Vorgang; `what` ist ein fester Name wie `chat-verlauf`.
#[tauri::command]
pub async fn diagnostics_ui_slow(what: String, millis: u32) {
    let name = diagnostics::sanitize_what(&what);
    diagnostics::log("oberflaeche", &format!("{name} dauerte {millis} ms"));
}
