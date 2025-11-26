use crate::error::{DbError, Result};
use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, Connection};
use std::{
    future::Future,
    sync::{Arc, Mutex},
};
use tokio::task;

pub type SqlitePool = Pool<SqliteConnectionManager>;
pub type SqliteConnection = PooledConnection<SqliteConnectionManager>;

const CREATE_SQLS: [&str; 4] = [
    "CREATE TABLE IF NOT EXISTS object_type (
  id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
  key TEXT NOT NULL
)",
    "CREATE UNIQUE INDEX IF NOT EXISTS index_object_types_key ON object_type (key)",
    "CREATE TABLE IF NOT EXISTS object_data (
  id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
  type_id INTEGER NOT NULL,
  json TEXT NOT NULL
)",
    "CREATE INDEX IF NOT EXISTS index_object_data_type_id ON object_data (type_id)",
];

const DELETE_SQLS: [&str; 4] = [
    "DROP INDEX IF EXISTS index_object_data_type_id",
    "DROP TABLE IF EXISTS object_data",
    "DROP INDEX IF EXISTS index_object_types_key",
    "DROP TABLE IF EXISTS object_type",
];

#[derive(Debug, Clone)]
pub struct DbConnManager {
    /// 读连接池 - 支持并发读操作
    read_pool: Arc<SqlitePool>,

    /// 写连接 - 单一连接，确保写操作串行化
    write_conn: Arc<Mutex<Connection>>,
}

impl DbConnManager {
    pub fn new(database_url: &str, read_max_count: u32) -> Result<Self> {
        // 创建读连接池
        let read_manager = SqliteConnectionManager::file(database_url);
        let read_pool = Pool::builder()
            .max_size(read_max_count) // 读连接池大小
            .build(read_manager)
            .map_err(DbError::Pool)?;

        // 创建单一写连接
        let write_conn = Connection::open(database_url).map_err(DbError::Database)?;

        // 为写连接启用 WAL 模式以提高并发性能
        write_conn
            .execute_batch(
                "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA cache_size=10000;",
            )
            .map_err(DbError::Database)?;

        Ok(DbConnManager {
            read_pool: Arc::new(read_pool),
            write_conn: Arc::new(Mutex::new(write_conn)),
        })
    }

    /// 获取读连接（从连接池）
    pub async fn get_read_connection(&self) -> Result<SqliteConnection> {
        let pool = self.read_pool.clone();
        task::spawn_blocking(move || pool.get().map_err(DbError::Pool))
            .await
            .unwrap()
    }

    /// 获取写连接（单一连接）
    fn get_write_connection(&self) -> Arc<Mutex<Connection>> {
        self.write_conn.clone()
    }

    /// 删除库
    pub fn delete(&self) -> Result<()> {
        let write_conn = self.get_write_connection();
        let conn: std::sync::MutexGuard<'_, Connection> = write_conn.lock().unwrap();
        for sql in DELETE_SQLS {
            conn.execute(sql, params![]).map_err(DbError::Database)?;
        }
        Ok(())
    }

    /// 创建库
    pub fn create(&self) -> Result<()> {
        let write_conn = self.get_write_connection();
        let conn = write_conn.lock()?;
        for sql in CREATE_SQLS {
            conn.execute(sql, params![]).map_err(DbError::Database)?;
        }
        Ok(())
    }

    /// 读操作
    pub async fn read<T, Fut, F>(&self, f: F) -> Result<T>
    where
        F: FnOnce(SqliteConnection) -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        let read_conn = self.get_read_connection();
        let conn: PooledConnection<SqliteConnectionManager> = read_conn.await?;
        let v = f(conn).await?;
        Ok(v)
    }

    /// 写操作
    pub async fn write<F, Fut, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(Arc<Mutex<Connection>>) -> Fut,
        Fut: Future<Output = Result<T>>,
    {
        let v = f(self.get_write_connection()).await?;
        Ok(v)
    }
}
