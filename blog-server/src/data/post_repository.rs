use async_trait::async_trait;
use sqlx::{PgPool, Row, postgres::PgRow};
use tracing::{error, info};

use crate::domain::{error::BlogError, post::Post};

#[async_trait]
pub trait PostRepository: Send + Sync {
    async fn create(&self, author_id: i64, title: &str, content: &str) -> Result<Post, BlogError>;
    async fn get_by_id(&self, id: i64) -> Result<Option<Post>, BlogError>;
    async fn update(&self, id: i64, title: &str, content: &str) -> Result<Post, BlogError>;
    async fn delete(&self, id: i64) -> Result<(), BlogError>;
    async fn list(&self, limit: u64, offset: u64) -> Result<(u64, Vec<Post>), BlogError>;
}

#[derive(Clone)]
pub struct PostgresPostRepository {
    pool: PgPool,
}

impl PostgresPostRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PostRepository for PostgresPostRepository {
    async fn create(&self, author_id: i64, title: &str, content: &str) -> Result<Post, BlogError> {
        let row = sqlx::query(
            r#"
            INSERT INTO posts (author_id, title, content)
            VALUES ($1, $2, $3)
            RETURNING id, author_id, title, content, created_at, updated_at
            "#
        )
        .bind(author_id)
        .bind(title)
        .bind(content)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to create post: {}", e);
            BlogError::Database(e.to_string())
        })?;
        
        let post = map_row(row)?;

        info!(post_id = %post.id, "post created");
        Ok(post)
    }

    async fn get_by_id(&self, id: i64) -> Result<Option<Post>, BlogError> {
        let row = sqlx::query(
            r#"
            SELECT id, author_id, title, content, created_at, updated_at
            FROM posts
            WHERE id = $1
            "#
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to fetch post {}: {}", id, e);
            BlogError::Database(e.to_string())
        })?;

        match row {
            Some(row) => Ok(Some(map_row(row)?)),
            None => Ok(None),
        }
    }

    async fn update(&self, id: i64, title: &str, content: &str) -> Result<Post, BlogError> {
        let row = sqlx::query(
            r#"
            UPDATE posts
            SET title = $1, content = $2, updated_at = NOW()
            WHERE id = $3
            RETURNING id, author_id, title, content, created_at, updated_at
            "#,
        )
        .bind(title)
        .bind(content)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to update post {}: {}", id, e);
            BlogError::Database(e.to_string())
        })?;

        match row {
            Some(row) => {
                let post = map_row(row)?;
                info!(post_id = %post.id, "post updated");
                Ok(post)
            }
            None => Err(BlogError::PostNotFound)
        }
    }

    async fn delete(&self, id: i64) -> Result<(), BlogError> {
        let res = sqlx::query("DELETE FROM posts WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| {
                error!("failed to delete post {}: {}", id, e);
                BlogError::Database(e.to_string())
            })?;
        if res.rows_affected() == 0 {
            return Err(BlogError::PostNotFound);
        }
        Ok(())
    }

    async fn list(&self, limit: u64, offset: u64) -> Result<(u64, Vec<Post>), BlogError> {
        let rows = sqlx::query(
            r#"
            SELECT id, author_id, title, content, created_at, updated_at
            FROM posts
            ORDER BY created_at DESC
            LIMIT $1
            OFFSET $2
            "#,
        )
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to list posts: {e}");
            BlogError::Database(e.to_string())
        })?;

        let posts = rows.into_iter()
            .map(map_row)
            .collect::<Result<Vec<_>, _>>()?;

        let total: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM posts
            "#,
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| {
            error!("failed to count posts: {e}");
            BlogError::Database(e.to_string())
        })?;

        Ok((total as u64, posts))
    }
}

fn map_row(row: PgRow) -> Result<Post, BlogError> {
    let decode_err = |e: sqlx::Error| BlogError::Internal(format!("row decode error: {}", e));

    Ok(Post {
        id: row.try_get("id").map_err(decode_err)?,
        author_id: row.try_get("author_id").map_err(decode_err)?,
        title: row.try_get("title").map_err(decode_err)?,
        content: row.try_get("content").map_err(decode_err)?,
        created_at: row.try_get("created_at").map_err(decode_err)?,
        updated_at: row.try_get("updated_at").map_err(decode_err)?,
    })
}