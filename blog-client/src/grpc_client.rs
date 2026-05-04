use tonic::{Request, metadata::MetadataValue, transport::Channel};

use crate::{errors::ClientError, models::{AuthResponse, ListPostsResponse, Post, User}, proto::{CreatePostRequest, DeletePostRequest, GetPostRequest, ListPostsRequest, LoginRequest, RegisterRequest, UpdatePostRequest, blog_service_client::BlogServiceClient}};

pub struct GrpcBlogClient {
    client: BlogServiceClient<Channel>,
}

impl GrpcBlogClient {
    pub async fn connect(endpoint: String) -> Result<Self, ClientError> {
        let client = BlogServiceClient::connect(endpoint).await?;
        Ok(Self { client })
    }

    pub async fn register(
        &mut self,
        username: String,
        email: String,
        password: String,
    ) -> Result<AuthResponse, ClientError> {
        let req = Request::new(RegisterRequest {email, password, username});
        let res = self.client.register(req).await?.into_inner();
        Ok(auth_response_from_proto(res)?)
    }

    pub async fn login(&mut self, username: String, password: String) -> Result<AuthResponse, ClientError> {
        let req = Request::new(LoginRequest {username, password});
        let res = self.client.login(req).await?.into_inner();
        Ok(auth_response_from_proto(res)?)
    }

    pub async fn create_post(
        &mut self,
        token: &str,
        title: String,
        content: String,
    ) -> Result<Post, ClientError> {
        let req = with_auth(
            token,
            CreatePostRequest {title, content},
        )?;
        let res = self.client.create_post(req).await?.into_inner();
        let post = res.post
            .ok_or_else(|| ClientError::InvalidRequest("missing post in post response".into()))?;
        Ok(post_from_proto(post)?)
    }

    pub async fn get_post(&mut self, id: i64) -> Result<Post, ClientError> {
        let req = Request::new(GetPostRequest { id });
        let res = self.client.get_post(req).await?.into_inner();
        let post = res.post
            .ok_or_else(|| ClientError::InvalidRequest("missing post in post response".into()))?;
        Ok(post_from_proto(post)?)
    }

    pub async fn update_post(
        &mut self,
        token: &str,
        id: i64,
        title: String,
        content: String,
    ) -> Result<Post, ClientError> {
        let req = with_auth(token, UpdatePostRequest { id, title, content })?;
        let res = self.client.update_post(req).await?.into_inner();
        let post = res.post
            .ok_or_else(|| ClientError::InvalidRequest("missing post in post response".into()))?;
        Ok(post_from_proto(post)?)
    }

    pub async fn delete_post(&mut self, token: &str, id: i64) -> Result<(), ClientError> {
        let req = with_auth(token, DeletePostRequest { id })?;
        self.client.delete_post(req).await?;
        Ok(())
    }

    pub async fn list_posts(&mut self, limit: u64, offset: u64) -> Result<ListPostsResponse, ClientError> {
        let req = Request::new(ListPostsRequest { limit, offset });
        let res = self.client.list_posts(req).await?.into_inner();
        Ok(ListPostsResponse {
            total: res.total,
            limit: res.limit,
            offset: res.offset,
            posts: res.posts.into_iter().map(post_from_proto).collect::<Result<Vec<_>, _>>()?,
        })
    }
}

fn auth_response_from_proto(
    res: crate::proto::AuthResponse,
) -> Result<AuthResponse, ClientError> {
    let user = res
        .user
        .ok_or_else(|| ClientError::InvalidRequest("missing user in auth response".into()))?;

    Ok(AuthResponse {
        token: res.token,
        user: user_from_proto(user)?,
    })
}

fn user_from_proto(user: crate::proto::User) -> Result<User, ClientError> {
    Ok(User {
        id: user.id as i64,
        username: user.username,
        email: user.email,
        created_at: timestamp_to_datetime(user.created_at)?,
    })
}

fn post_from_proto(post: crate::proto::Post) -> Result<Post, ClientError> {
    Ok(Post {
        id: post.id as i64,
        author_id: post.author_id as i64,
        title: post.title,
        content: post.content,
        created_at: timestamp_to_datetime(post.created_at)?,
        updated_at: timestamp_to_datetime(post.updated_at)?,
    })
}

fn timestamp_to_datetime(
    ts: Option<prost_types::Timestamp>,
) -> Result<chrono::DateTime<chrono::Utc>, ClientError> {
    let ts = ts.ok_or_else(|| {
        ClientError::InvalidRequest("missing timestamp".into())
    })?;

    chrono::DateTime::from_timestamp(ts.seconds, ts.nanos as u32)
        .ok_or_else(|| ClientError::InvalidRequest("invalid timestamp".into()))
}

fn with_auth<T>(token: &str, message: T) -> Result<Request<T>, ClientError> {
    let mut req = Request::new(message);
    let value = format!("Bearer {token}")
        .parse::<MetadataValue<_>>()
        .map_err(|e| ClientError::InvalidRequest(e.to_string()))?;
    req.metadata_mut().insert("authorization", value);
    Ok(req)
}