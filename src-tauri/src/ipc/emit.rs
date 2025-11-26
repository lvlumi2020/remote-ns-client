use std::sync::Mutex;

use tauri::Emitter;
use tauri_macros::emit_fn;

static APP: Mutex<Option<tauri::AppHandle>> = Mutex::new(None);

pub fn set_app(app: tauri::AppHandle) {
    if let Ok(mut app_handle) = APP.lock() {
        *app_handle = Some(app);
    }
}

fn get_app() -> Option<tauri::AppHandle> {
    if let Ok(app) = APP.lock() {
        return app.clone();
    }
    return None;
}

/// 推送设备ID列表
#[emit_fn]
pub fn device_ids(ids: Vec<u32>) -> () {}

/// 推送局域网服务运行状态
#[emit_fn]
pub fn lan_is_running(running: bool) -> () {}
