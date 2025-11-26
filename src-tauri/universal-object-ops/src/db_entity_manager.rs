use crate::db_conn_manager::DbConnManager;
use crate::error::Result;

#[derive(Debug, Clone)]
pub struct DBEntityManager {
    /// 数据库连接
    pub conn_manager: DbConnManager,
}

impl DBEntityManager {
    /// 初始化
    pub fn new(conn_str: String, read_max_count: u32) -> Result<Self> {
        let model_manager = Self {
            conn_manager: DbConnManager::new(&conn_str, read_max_count)?,
        };
        // 异步创建数据库表
        model_manager.conn_manager.create()?;

        Ok(model_manager)
    }
}
