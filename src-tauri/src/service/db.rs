use dirs::home_dir;
use std::sync::LazyLock;

use std::path::PathBuf;
use tokio::sync::Mutex;

use universal_object_ops::{DBEntityManager, DbOperator, ObjectData};

pub static OPERATOR: LazyLock<Mutex<Result<DBEntityManager, String>>> = LazyLock::new(|| {
    Mutex::new(DBEntityManager::new(default_db_file_path(), 10).map_err(|e| e.to_string()))
});

/// 获取对象类型ID
pub async fn get_type_id(key: &str) -> Result<i64, String> {
    let operator = OPERATOR.lock().await;
    let operator = operator.as_ref()?;
    let id = operator
        .find_or_insert_type_id(key)
        .await
        .map_err(|e| format!("获取对象ID失败: {:?}", e))?;
    return Ok(id);
}

/// 获取数据
pub async fn get_data(id: i64) -> Result<Option<String>, String> {
    let operator = OPERATOR.lock().await;
    let operator = operator.as_ref()?;
    let data = operator
        .find::<ObjectData>(id)
        .await
        .map_err(|e| format!("获取数据失败: {:?}", e))?;
    if let Some(data) = data {
        return Ok(Some(data.json));
    }
    return Ok(None);
}

/// 添加数据
pub async fn add_data(type_id: i64, data: String) -> Result<i64, String> {
    let operator = OPERATOR.lock().await;
    let operator = operator.as_ref()?;
    let mut data = ObjectData {
        id: 0,
        type_id,
        json: data,
    };
    operator
        .insert(&mut data)
        .await
        .map_err(|e| format!("添加数据失败: {:?}", e))?;
    return Ok(data.id);
}

/// 修改数据
pub async fn edit_data(id: i64, data: String) -> Result<(), String> {
    let operator = OPERATOR.lock().await;
    let operator = operator.as_ref()?;
    let existing_data = operator
        .find::<ObjectData>(id)
        .await
        .map_err(|e| format!("查找数据失败: {:?}", e))?;

    if let Some(mut existing_data) = existing_data {
        // 更新数据内容
        existing_data.json = data;
        operator
            .update(&existing_data)
            .await
            .map_err(|e| format!("更新数据失败: {:?}", e))?;
        Ok(())
    } else {
        Err(format!("ID为 {} 的数据不存在", id))
    }
}

/// 删除数据
pub async fn remove_data(id: i64) -> Result<(), String> {
    let operator = OPERATOR.lock().await;
    let operator = operator.as_ref()?;
    let existing_data = operator
        .find::<ObjectData>(id)
        .await
        .map_err(|e| format!("查找数据失败: {:?}", e))?;

    if existing_data.is_some() {
        operator
            .delete::<ObjectData>(id)
            .await
            .map_err(|e| format!("删除数据失败: {:?}", e))?;
        Ok(())
    } else {
        Err(format!("ID为 {} 的数据不存在", id))
    }
}

/// 批量删除数据（根据类型ID）
pub async fn clear_data(type_id: i64) -> Result<(), String> {
    let operator = OPERATOR.lock().await;
    let operator = operator.as_ref()?;
    operator
        .batch_delete_data(type_id)
        .await
        .map_err(|e| format!("批量删除数据失败: {:?}", e))?;
    Ok(())
}

/// 获取指定类型的所有数据
pub async fn get_datas(type_id: i64) -> Result<Vec<ObjectData>, String> {
    let operator = OPERATOR.lock().await;
    let operator = operator.as_ref()?;
    let data_list = operator
        .object_datas(type_id)
        .await
        .map_err(|e| format!("获取类型数据失败: {:?}", e))?;
    Ok(data_list)
}

fn default_db_file_path() -> String {
    let project_name = env!("CARGO_PKG_NAME");
    if let Some(usr_root) = home_dir() {
        return usr_root
            .join(format!(".{}", project_name))
            .join("data.db")
            .to_string_lossy()
            .to_string();
    }
    PathBuf::from(format!("{}.db", project_name))
        .to_string_lossy()
        .to_string()
}
