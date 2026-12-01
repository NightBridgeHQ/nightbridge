fn main() {
    tauri::Builder::default()
        .manage(std::sync::Mutex::new(nightbridge_gui::EmbeddedDaemonManager::default()))
        .invoke_handler(tauri::generate_handler![
            nightbridge_gui::gui_embedded_daemon_status,
            nightbridge_gui::gui_load_settings,
            nightbridge_gui::gui_save_settings,
            nightbridge_gui::gui_start_embedded_daemon,
            nightbridge_gui::gui_stop_embedded_daemon
        ])
        .run(tauri::generate_context!())
        .expect("failed to run NightBridge GUI");
}
