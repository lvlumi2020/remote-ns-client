use std::sync::{Arc, Mutex};

use crate::db_conn_manager::SqliteConnection;
use crate::error::Result;
use crate::models::{ObjectData, ObjectType};
use rusqlite::{params, Connection, Row};

/// Entity trait 定义了数据库实体的基本操作
#[async_trait::async_trait]
pub trait Entity: Sized + Send + Sync {
    /// 设置实体的 ID
    fn set_id(&mut self, id: i64);

    /// 从数据库行转换为实体对象
    fn conver(row: &Row) -> rusqlite::Result<Self>;

    /// 插入 SQL 语句常量
    const INSERT_SQL: &'static str;
    /// 更新 SQL 语句常量
    const UPDATE_SQL: &'static str;
    /// 删除 SQL 语句常量
    const DELETE_SQL: &'static str;
    /// 查询单个记录 SQL 语句常量
    const FIND_SQL: &'static str;
    /// 查询所有记录 SQL 语句常量
    const ALL_SQL: &'static str;

    /// 插入实体
    async fn insert(&mut self, conn: Arc<Mutex<Connection>>) -> Result<()>;

    /// 更新实体
    async fn update(&self, conn: Arc<Mutex<Connection>>) -> Result<()>;

    /// 删除实体
    async fn delete(conn: Arc<Mutex<Connection>>, id: i64) -> Result<()>;

    /// 根据ID查询单个实体
    async fn find(conn: SqliteConnection, id: i64) -> Result<Option<Self>> {
        let result = conn.query_row(Self::FIND_SQL, params![id], |row| Self::conver(row));
        match result {
            Ok(entity) => Ok(Some(entity)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// 查询所有实体
    async fn all(conn: SqliteConnection) -> Result<Vec<Self>> {
        let mut stmt = conn.prepare(Self::ALL_SQL)?;
        let rows = stmt.query_map([], |row| Self::conver(row))?;
        let mut entities = Vec::new();
        for row in rows {
            entities.push(row?);
        }
        Ok(entities)
    }
}

impl ObjectType {
    pub async fn find_or_insert(conn: Arc<Mutex<Connection>>, key: &str) -> Result<i64> {
        let mut conn = conn.lock()?;
        let tran = conn.transaction()?;
        let _ = tran.execute(
            "INSERT OR IGNORE INTO object_type (key) VALUES (?)",
            params![key],
        )?;

        let id = tran.query_row(
            "SELECT id FROM object_type WHERE key = ?",
            params![key],
            |row| row.get::<_, i64>(0),
        )?;
        tran.commit()?;
        Ok(id)
    }
}

#[async_trait::async_trait]
impl Entity for ObjectType {
    const INSERT_SQL: &'static str = "INSERT INTO object_type (key) VALUES (?) RETURNING id";
    const UPDATE_SQL: &'static str = "UPDATE object_type SET key = ? WHERE id = ?";
    const DELETE_SQL: &'static str = "DELETE FROM object_type WHERE id = ?";
    const FIND_SQL: &'static str = "SELECT id, key FROM object_type WHERE id = ?";
    const ALL_SQL: &'static str = "SELECT id, key FROM object_type ORDER BY id";

    impl_entity_set_id!();

    fn conver(row: &Row) -> rusqlite::Result<Self> {
        Ok(ObjectType {
            id: row.get(0)?,
            key: row.get(1)?,
        })
    }

    async fn insert(&mut self, conn: Arc<Mutex<Connection>>) -> Result<()> {
        let conn = conn.lock()?;

        // 尝试直接插入，如果key重复会失败
        let result = conn.query_row(ObjectType::INSERT_SQL, params![self.key], |row| row.get(0));

        match result {
            Ok(id) => {
                // 成功插入，返回新的id
                self.set_id(id);
                if cfg!(debug_assertions) {
                    println!("成功插入，获得id: {}", id);
                }
            }
            Err(e) => {
                if cfg!(debug_assertions) {
                    println!("插入失败，错误: {:?}", e);
                }
                // 任何插入失败都认为是key重复，设置id为0
                self.set_id(0);
            }
        }
        Ok(())
    }

    async fn update(&self, conn: Arc<Mutex<Connection>>) -> Result<()> {
        let conn = conn.lock()?;
        let affected_rows = conn.execute(ObjectType::UPDATE_SQL, params![self.key, self.id])?;
        if cfg!(debug_assertions) {
            if affected_rows == 0 {
                println!("更新失败：未找到id为{}的记录", self.id);
            } else {
                println!("成功更新id为{}的记录", self.id);
            }
        }
        Ok(())
    }

    async fn delete(conn: Arc<Mutex<Connection>>, id: i64) -> Result<()> {
        let mut conn = conn.lock()?;
        let tran = conn.transaction()?;

        // 先删除关联的ObjectData记录
        let data_count = tran.execute(ObjectData::BATCH_DELETE_SQL, params![id])?;

        // 再删除ObjectType记录
        let affected_rows = tran.execute(ObjectType::DELETE_SQL, params![id])?;

        // 提交事务
        tran.commit()?;

        if cfg!(debug_assertions) {
            if affected_rows == 0 {
                println!("删除失败：未找到id为{}的记录", id);
            } else {
                println!(
                    "成功删除id为{}的记录，同时删除了{}条关联数据",
                    id, data_count
                );
            }
        }
        Ok(())
    }
}

impl ObjectData {
    const BATCH_DELETE_SQL: &'static str = "DELETE FROM object_data WHERE type_id = ?";

    /// 根据type_id查询所有相关的ObjectData记录
    pub async fn object_datas(conn: SqliteConnection, type_id: i64) -> Result<Vec<ObjectData>> {
        let mut stmt = conn
            .prepare("SELECT id, type_id, json FROM object_data WHERE type_id = ? ORDER BY id")?;
        let rows = stmt.query_map(params![type_id], |row| ObjectData::conver(row))?;
        let mut entities = Vec::new();
        for row in rows {
            entities.push(row?);
        }
        if cfg!(debug_assertions) {
            println!(
                "查询到{}条type_id为{}的ObjectData记录",
                entities.len(),
                type_id
            );
        }
        Ok(entities)
    }

    pub async fn batch_delete(conn: Arc<Mutex<Connection>>, type_id: i64) -> Result<()> {
        let conn = conn.lock()?;
        conn.execute(Self::BATCH_DELETE_SQL, params![type_id])?;
        if cfg!(debug_assertions) {
            println!("成功删除type_id为{}的数据", type_id);
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl Entity for ObjectData {
    const INSERT_SQL: &'static str =
        "INSERT INTO object_data (type_id, json) VALUES (?, ?) RETURNING id";
    const UPDATE_SQL: &'static str = "UPDATE object_data SET type_id = ?, json = ? WHERE id = ?";
    const DELETE_SQL: &'static str = "DELETE FROM object_data WHERE id = ?";
    const FIND_SQL: &'static str = "SELECT id, type_id, json FROM object_data WHERE id = ?";
    const ALL_SQL: &'static str = "SELECT id, type_id, json FROM object_data ORDER BY id";

    impl_entity_set_id!();

    fn conver(row: &Row) -> rusqlite::Result<Self> {
        Ok(ObjectData {
            id: row.get(0)?,
            type_id: row.get(1)?,
            json: row.get(2)?,
        })
    }

    async fn insert(&mut self, conn: Arc<Mutex<Connection>>) -> Result<()> {
        let conn = conn.lock()?;
        let id = conn.query_row(
            ObjectData::INSERT_SQL,
            params![self.type_id, &self.json],
            |row| row.get(0),
        )?;
        self.set_id(id);
        Ok(())
    }

    async fn update(&self, conn: Arc<Mutex<Connection>>) -> Result<()> {
        let conn = conn.lock()?;
        let affected_rows = conn.execute(
            ObjectData::UPDATE_SQL,
            params![self.type_id, &self.json, self.id],
        )?;
        if cfg!(debug_assertions) {
            if affected_rows == 0 {
                println!("更新失败：未找到id为{}的记录", self.id);
            } else {
                println!("成功更新id为{}的记录", self.id);
            }
        }
        Ok(())
    }

    async fn delete(conn: Arc<Mutex<Connection>>, id: i64) -> Result<()> {
        let conn = conn.lock()?;
        let affected_rows = conn.execute(ObjectData::DELETE_SQL, params![id])?;
        if cfg!(debug_assertions) {
            if affected_rows == 0 {
                println!("删除失败：未找到id为{}的记录", id);
            } else {
                println!("成功删除id为{}的记录", id);
            }
        }
        Ok(())
    }
}
