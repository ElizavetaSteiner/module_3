use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::{errors::ClientError, models::{AuthResponse, ListPostsResponse, Post}};

pub struct HttpBlogClient {
    base_url: String,
    client: reqwest::Client,
}

impl HttpBlogClient {
    pub fn new(base_url: String) -> Self {
        Self {
            base_url,
            client: reqwest::Client::new(),
        }
    }

    pub async fn register(
        &self,
        username: String,
        email: String,
        password: String,
    ) -> Result<AuthResponse, ClientError> {
        let res = self.client
            .post(format!("{}/api/auth/register", self.base_url))
            .json(&json!({
                "username": username,
                "email": email,
                "password": password
            }))
            .send()
            .await?;

        handle_response(res).await
    }

    pub async fn login(
        &self,
        username: String,
        password: String,
    ) -> Result<AuthResponse, ClientError> {
        let res = self.client
            .post(format!("{}/api/auth/login", self.base_url))
            .json(&json!({
                "username": username,
                "password": password
            }))
            .send()
            .await?;

        handle_response(res).await
    }

    pub async fn create_post(
        &self,
        token: &str,
        title: String,
        content: String,    
    ) -> Result<Post, ClientError> {
        let res = self.client
            .post(format!("{}/api/posts", self.base_url))
            .bearer_auth(token)
            .json(&json!({
                "title": title,
                "content": content,
            }))
            .send()
            .await?;

        handle_response(res).await
    }

    pub async fn get_post(&self, id: i64) -> Result<Post, ClientError> {
        let res = self.client
            .get(format!("{}/api/posts/{}", self.base_url, id))
            .send()
            .await?;

        handle_response(res).await
    }

    pub async fn update_post(
        &self,
        token: &str,
        id: i64,
        title: String,
        content: String, 
    ) -> Result<Post, ClientError> {
        let res = self.client
            .put(format!("{}/api/posts/{}", self.base_url, id))
            .bearer_auth(token)
            .json(&json!({
                "title": title,
                "content": content,
            }))
            .send()
            .await?;
        handle_response(res).await
    }

    pub async fn delete_post(
        &self,
        token: &str,
        id: i64,
    ) -> Result<(), ClientError> {
        let res = self.client
            .delete(format!("{}/api/posts/{}", self.base_url, id))
            .bearer_auth(token)
            .send()
            .await?;

        match res.status() {
            StatusCode::NO_CONTENT | StatusCode::OK => Ok(()),
            StatusCode::UNAUTHORIZED => Err(ClientError::Unauthorized),
            StatusCode::NOT_FOUND => Err(ClientError::NotFound),
            status => Err(ClientError::InvalidRequest(format!(
                "unexpected HTTP status: {status}"
            ))),
        }
    }

    pub async fn list_posts(&self, limit: u64, offset: u64) -> Result<ListPostsResponse, ClientError> {
        let res = self.client
            .get(format!("{}/api/posts", self.base_url))
            .query(&[
                ("limit", limit.to_string()),
                ("offset", offset.to_string()),
            ])
            .send()
            .await?;
        handle_response(res).await
    }

}

async fn handle_response<T: DeserializeOwned>(res: reqwest::Response) -> Result<T, ClientError> {
    match res.status() {
        StatusCode::OK | StatusCode::CREATED => Ok(res.json::<T>().await?),
        StatusCode::UNAUTHORIZED => Err(ClientError::Unauthorized),
        StatusCode::NOT_FOUND => Err(ClientError::NotFound),
        StatusCode::BAD_REQUEST => Err(ClientError::BadRequest),
        StatusCode::CONFLICT => Err(ClientError::Conflict),
        status => {
            let text = res.text().await.unwrap_or_default();
            Err(ClientError::InvalidRequest(format!(
                "unexpected HTTP status {status}: {text}"
            )))
        }
    }
}