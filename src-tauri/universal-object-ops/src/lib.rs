//! # 通用对象操作库
//!
//! 这是一个基于SQLite的轻量级ORM框架，专为Tauri应用程序设计。
//! 提供了简单易用的数据库操作接口，支持泛型实体操作。
//!
//! ## 特性
//!
//! - 🚀 轻量级：基于SQLite，无需额外数据库服务
//! - 🔧 易用性：简单的CRUD操作接口
//! - 🎯 类型安全：完全的Rust类型检查
//! - 🔄 异步支持：基于tokio的异步操作
//! - 📦 Tauri友好：专为Tauri应用优化
//!
//! ## 快速开始
//!
//! ```rust
//! use universal_object_ops::*;
//!
//! // 定义你的数据模型
//! #[derive(Debug, Clone, Serialize, Deserialize)]
//! pub struct User {
//!     pub id: i64,
//!     pub name: String,
//!     pub email: String,
//! }
//!
//! // 实现Entity trait
//! impl Entity for User {
//!     // 实现必要的方法...
//! }
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     // 创建数据库管理器
//!     let db_manager = DBEntityManager::new("app.db").await?;
//!     
//!     // 创建用户
//!     let mut user = User {
//!         id: 0,
//!         name: "张三".to_string(),
//!         email: "zhangsan@example.com".to_string(),
//!     };
//!     
//!     // 插入用户
//!     db_manager.insert(&mut user).await?;
//!     
//!     // 查询用户
//!     let users = db_manager.all::<User>().await?;
//!     
//!     Ok(())
//! }
//! ```

#[macro_use]
mod r#macro;

mod db_conn_manager;
mod db_entity_manager;
mod db_operator;
mod entity;
mod error;
mod models;

// 重新导出公共API
pub use db_conn_manager::*;
pub use db_entity_manager::*;
pub use db_operator::*;
pub use entity::*;
pub use error::*;
pub use models::*;

// 重新导出常用的外部依赖
pub use rusqlite;
pub use serde::{Deserialize, Serialize};
pub use tokio;

/// 库版本信息
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 库名称
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// 库描述
pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
        assert!(!NAME.is_empty());
    }
}
