use serde::{Deserialize, Serialize};

/// 数据库行转换接口
/// 定义了从数据库行转换为结构体的标准方法

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectType {
    pub id: i64,
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectData {
    pub id: i64,
    pub type_id: i64,
    pub json: String,
}
