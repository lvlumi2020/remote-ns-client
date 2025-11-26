mod config;
mod ipc;
mod service;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let app_handle = app.handle();
            ipc::emit::set_app(app_handle.clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::comm::lan_start,
            ipc::comm::lan_stop,
            ipc::comm::get_data,
            ipc::comm::add_data,
            ipc::comm::edit_data,
            ipc::comm::remove_data,
            ipc::comm::clear_data,
            ipc::comm::get_datas,
            ipc::comm::get_type_id,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
