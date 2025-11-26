use crate::db_entity_manager::DBEntityManager;
use crate::entity::Entity;
use crate::error::Result;
use crate::models::ObjectData;
use crate::ObjectType;

#[async_trait::async_trait]
pub trait DbOperator<T: Entity>: Send + Sync {
    async fn insert(&self, t: &mut T) -> Result<()>;
    async fn update(&self, t: &T) -> Result<()>;
}

#[async_trait::async_trait]
impl<T: Entity> DbOperator<T> for DBEntityManager {
    async fn insert(&self, t: &mut T) -> Result<()> {
        self.conn_manager
            .write(|conn| async move {
                t.insert(conn).await?;
                Ok(())
            })
            .await?;
        Ok(())
    }
    async fn update(&self, t: &T) -> Result<()> {
        self.conn_manager
            .write(|conn| async move {
                t.update(conn).await?;
                Ok(())
            })
            .await?;
        Ok(())
    }
}

impl DBEntityManager {
    pub async fn delete<T: Entity>(&self, id: i64) -> Result<()> {
        self.conn_manager
            .write(|conn| async move {
                T::delete(conn, id).await?; // 这里有问题
                Ok(())
            })
            .await?;
        Ok(())
    }

    pub async fn find<T: Entity>(&self, id: i64) -> Result<Option<T>> {
        let value = self
            .conn_manager
            .read(|conn| async move {
                let v = T::find(conn, id).await?;
                Ok(v)
            })
            .await?;
        Ok(value)
    }

    pub async fn all<T: Entity>(&self) -> Result<Vec<T>> {
        let value = self
            .conn_manager
            .read(|conn| async move {
                let v = T::all(conn).await?;
                Ok(v)
            })
            .await?;
        Ok(value)
    }

    pub async fn find_or_insert_type_id(&self, key: &str) -> Result<i64> {
        let value = self
            .conn_manager
            .write(|conn| async move {
                let v = ObjectType::find_or_insert(conn, key).await?;
                Ok(v)
            })
            .await?;
        Ok(value)
    }

    pub async fn batch_delete_data(&self, type_id: i64) -> Result<()> {
        self.conn_manager
            .write(|conn| async move {
                ObjectData::batch_delete(conn, type_id).await?;
                Ok(())
            })
            .await?;
        Ok(())
    }

    pub async fn object_datas(&self, type_id: i64) -> Result<Vec<ObjectData>> {
        let value = self
            .conn_manager
            .read(|conn| async move {
                let v = ObjectData::object_datas(conn, type_id).await?;
                Ok(v)
            })
            .await?;
        Ok(value)
    }
}
