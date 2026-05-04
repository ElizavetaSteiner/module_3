use crate::{errors::ClientError, grpc_client::GrpcBlogClient, http_client::HttpBlogClient, models::{AuthResponse, ListPostsResponse, Post}};

pub mod proto {
    tonic::include_proto!("blog");
}

pub mod errors;
pub mod grpc_client;
pub mod http_client;
pub mod models;

#[derive(Debug, Clone)]
pub enum Transport {
    Http(String),
    Grpc(String),
}

pub struct BlogClient {
    transport: Transport,
    http_client: Option<HttpBlogClient>,
    grpc_client: Option<GrpcBlogClient>,
    token: Option<String>,
}

impl BlogClient {
    pub async fn new(transport: Transport) -> Result<Self, ClientError> {
        match transport.clone() {
            Transport::Http(url) => Ok(Self {
                transport,
                http_client: Some(HttpBlogClient::new(url)),
                grpc_client: None,
                token: None,
            }),
            Transport::Grpc(url) => Ok(Self {
                transport,
                http_client: None,
                grpc_client: Some(GrpcBlogClient::connect(url).await?),
                token: None,
            })
        }
    }

    pub async fn set_token(&mut self, token: impl Into<String>) {
        self.token = Some(token.into());
    }

    pub async fn get_token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub async fn register(
        &mut self,
        username: String,
        email: String,
        password: String,
    ) -> Result<AuthResponse, ClientError> {
        let response = match &mut self.http_client {
            Some(client) => client.register(username, email, password).await?,
            None => self.grpc_client_mut()?.register(username, email, password).await?
        };

        self.set_token(response.token.clone()).await;
        Ok(response)
    }

    pub async fn login(&mut self, username: String, password: String) -> Result<AuthResponse, ClientError> {
        let response = match &mut self.http_client {
            Some(client) => client.login(username, password).await?,
            None => self.grpc_client_mut()?.login(username, password).await?
        };
        self.set_token(response.token.clone()).await;
        Ok(response)
    }

    pub async fn create_post(&mut self, title: String, content: String) -> Result<Post, ClientError> {
        let token = self.get_token().await
            .ok_or_else(|| ClientError::Unauthorized)?.to_owned();
        match &mut self.http_client {
            Some(client) => client.create_post(token.as_str(), title, content).await,
            None => self.grpc_client_mut()?.create_post(token.as_str(), title, content).await
        }
    }

    pub async fn get_post(&mut self, id: i64) -> Result<Post, ClientError> {
        match &mut self.http_client {
            Some(client) => client.get_post(id).await,
            None => self.grpc_client_mut()?.get_post(id).await
        }
    }

    pub async fn update_post(&mut self, id: i64, title: String, content: String) -> Result<Post, ClientError> {
        let token = self.get_token().await
            .ok_or_else(|| ClientError::Unauthorized)?.to_owned();
        match &mut self.http_client {
            Some(client) => client.update_post(token.as_str(), id, title, content).await,
            None => self.grpc_client_mut()?.update_post(token.as_str(), id, title, content).await
        }
    }

    pub async fn delete_post(&mut self, id: i64) -> Result<(), ClientError> {
        let token = self.get_token().await
            .ok_or_else(|| ClientError::Unauthorized)?.to_owned();
        match &mut self.http_client {
            Some(client) => client.delete_post(token.as_str(), id).await,
            None => self.grpc_client_mut()?.delete_post(token.as_str(), id).await
        }
    }

    pub async fn list_posts(&mut self, limit: u64, offset: u64) -> Result<ListPostsResponse, ClientError> {
        match &mut self.http_client {
            Some(client) => client.list_posts(limit, offset).await,
            None => self.grpc_client_mut()?.list_posts(limit, offset).await
        }
    }

    fn grpc_client_mut(&mut self) -> Result<&mut GrpcBlogClient, ClientError> {
        self.grpc_client
            .as_mut()
            .ok_or_else(|| ClientError::InvalidRequest("gRPC client is not initialized".into()))
    }
}
