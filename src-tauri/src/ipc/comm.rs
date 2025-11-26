use crate::service::db;
use crate::service::lan::LAN_SERVICE;
use serde::{Deserialize, Serialize};
use tauri::command;

type Result<T> = std::result::Result<T, String>;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ObjectItem {
    id: String,
    json: String,
}

/// 获取对象类型ID
#[command]
pub async fn get_type_id(key: String) -> Result<String> {
    #[cfg(debug_assertions)]
    println!("[DEBUG] get_type_id called with key: {}", key);
    let type_id = db::get_type_id(&key).await?;
    Ok(type_id.to_string())
}

/// 获取数据
#[command]
pub async fn get_data(id: String) -> Result<Option<String>> {
    #[cfg(debug_assertions)]
    println!("[DEBUG] get_data called with id: {}", id);
    let id_i64 = to_i64(&id)?;
    db::get_data(id_i64).await
}

/// 添加数据
#[command]
pub async fn add_data(type_id: String, data: String) -> Result<String> {
    #[cfg(debug_assertions)]
    println!(
        "[DEBUG] add_data called with type_id: {}, data: {}",
        type_id, data
    );
    let type_id_i64 = to_i64(&type_id)?;
    let new_id = db::add_data(type_id_i64, data).await?;
    Ok(new_id.to_string())
}

/// 修改数据
#[command]
pub async fn edit_data(id: String, data: String) -> Result<()> {
    #[cfg(debug_assertions)]
    println!("[DEBUG] edit_data called with id: {}, data: {}", id, data);
    let id_i64 = to_i64(&id)?;
    db::edit_data(id_i64, data).await
}

/// 删除数据
#[command]
pub async fn remove_data(id: String) -> Result<()> {
    #[cfg(debug_assertions)]
    println!("[DEBUG] remove_data called with id: {}", id);
    let id_i64 = to_i64(&id)?;
    db::remove_data(id_i64).await
}

/// 批量删除数据（根据类型ID）
#[command]
pub async fn clear_data(type_id: String) -> Result<()> {
    #[cfg(debug_assertions)]
    println!("[DEBUG] clear_data called with type_id: {}", type_id);
    let type_id_i64 = to_i64(&type_id)?;
    db::clear_data(type_id_i64).await
}

/// 获取指定类型的所有数据
#[command]
pub async fn get_datas(type_id: String) -> Result<Vec<ObjectItem>> {
    #[cfg(debug_assertions)]
    println!("[DEBUG] get_datas called with type_id: {}", type_id);
    let type_id_i64 = to_i64(&type_id)?;
    let datas = db::get_datas(type_id_i64).await?;
    let mut result = Vec::new();
    for data in datas {
        result.push(ObjectItem {
            id: data.id.to_string(),
            json: data.json,
        });
    }
    Ok(result)
}

/// 启动局域网设备搜索服务
#[command]
pub async fn lan_start() -> Result<()> {
    let mut lan_service = LAN_SERVICE.lock().await;
    lan_service.start().await
}

/// 停止局域网设备搜索服务
#[command]
pub async fn lan_stop() -> Result<()> {
    let mut lan_service = LAN_SERVICE.lock().await;
    lan_service.stop().await
}

fn to_i64(number_str: &str) -> Result<i64> {
    let number = number_str
        .parse::<i64>()
        .map_err(|e| format!("无效的数字格式: {}", e))?;
    Ok(number)
}
