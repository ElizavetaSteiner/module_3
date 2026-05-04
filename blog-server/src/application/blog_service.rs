use std::sync::Arc;

use crate::data::post_repository::PostRepository;
use crate::domain::{post::Post, error::BlogError};

#[derive(Debug, Clone)]
pub struct BlogService<R: PostRepository + 'static> {
    repo: Arc<R>,
}

impl<R> BlogService<R>
where R: PostRepository + 'static,
{
    pub fn new(repo: Arc<R>) -> Self {
        Self { repo }
    }

    pub async fn create_post(&self, author_id: i64, title: String, content: String) -> Result<Post, BlogError> {
        self.repo.create(author_id, title.as_str(), content.as_str()).await
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, BlogError> {
        self.repo.get_by_id(id).await?.ok_or(BlogError::PostNotFound)
    }

    pub async fn update_post(&self, user_id: i64, post_id: i64, title: String, content: String) -> Result<Post, BlogError> {
        let post = self.repo.get_by_id(post_id).await?.ok_or(BlogError::PostNotFound)?;
        if post.author_id != user_id {
            return Err(BlogError::Forbidden);
        }
        self.repo.update(post_id, title.as_str(), content.as_str()).await
    }

    pub async fn delete_post(&self, user_id: i64, post_id: i64) -> Result<(), BlogError> {
        let post = self.repo.get_by_id(post_id).await?.ok_or(BlogError::PostNotFound)?;
        if post.author_id != user_id {
            return Err(BlogError::Forbidden);
        }
        self.repo.delete(post_id).await
    }

    pub async fn list_posts(&self, limit: u64, offset: u64) -> Result<(u64, Vec<Post>), BlogError> {
        self.repo.list(limit, offset).await
    }
}