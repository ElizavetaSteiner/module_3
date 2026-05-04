
use std::sync::Arc;

use chrono::{DateTime, Utc};
use prost_types::Timestamp;
use tonic::{Request, Response, Status};

use crate::{application::{auth_service::AuthService, blog_service::BlogService}, blog::{AuthResponse, CreatePostRequest, DeletePostRequest, GetPostRequest, ListPostsRequest, ListPostsResponse, LoginRequest, Post, PostResponse, RegisterRequest, UpdatePostRequest, User, blog_service_server}, data::{post_repository::PostgresPostRepository}, domain::error::BlogError, infrastructure::jwt::JwtService};

pub struct BlogGrpcService {
    auth_service: Arc<AuthService>,
    blog_service: BlogService<PostgresPostRepository>,
    jwt_service: JwtService,
}

impl BlogGrpcService {
    pub fn new(
        auth_service: Arc<AuthService>,
        blog_service: BlogService<PostgresPostRepository>,
        jwt_service: JwtService,
    ) -> Self {
        Self { auth_service, blog_service, jwt_service }
    }

    fn verify_auth<T>(&self, request: &Request<T>) -> Result<i64, Status> {
        let header = request
            .metadata()
            .get("authorization")
            .ok_or_else(|| Status::unauthenticated("missing authorization header"))?;

        let header = header
            .to_str()
            .map_err(|_| Status::unauthenticated("invalid authorization header"))?;

        let token = header
            .strip_prefix("Bearer ")
            .ok_or_else(|| Status::unauthenticated("invalid bearer token"))?;

        let claims = self
            .jwt_service
            .verify_token(token)
            .map_err(|_| Status::unauthenticated("invalid or expired token"))?;

        Ok(claims.user_id)
    }
}

#[tonic::async_trait]
impl blog_service_server::BlogService for BlogGrpcService {
    async fn register(&self, request: Request<RegisterRequest>) -> Result<Response<AuthResponse>, Status> {
        let req = request.into_inner();

        let (token, user) = self.auth_service
            .register(req.username, req.email, req.password)
            .await
            .map_err(blog_error_to_status)?;

        Ok(Response::new(AuthResponse {
            token,
            user: Some(user_to_proto(user)),
        }))
    }

    async fn login(&self, request: Request<LoginRequest>) -> Result<Response<AuthResponse>, Status> {
        let req = request.into_inner();

        let (token, user) = self.auth_service
            .login(&req.username, &req.password)
            .await
            .map_err(blog_error_to_status)?;

        Ok(Response::new(AuthResponse {
            token,
            user: Some(user_to_proto(user)),
        }))
    }

    async fn create_post(&self, request: Request<CreatePostRequest>) -> Result<Response<PostResponse>, Status> {
        let user_id = self.verify_auth(&request)?;
        let req = request.into_inner();

        let post = self.blog_service
            .create_post(user_id, req.title, req.content)
            .await
            .map_err(blog_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(post_to_proto(post)),
        }))
    }

    async fn get_post(&self, request: Request<GetPostRequest>) -> Result<Response<PostResponse>, Status> {
        let req = request.into_inner();

        let post = self.blog_service
            .get_post(req.id as i64)
            .await
            .map_err(blog_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(post_to_proto(post)),
        }))
    }

    async fn update_post(&self, request: Request<UpdatePostRequest>) -> Result<Response<PostResponse>, Status> {
        let user_id = self.verify_auth(&request)?;
        let req = request.into_inner();

        let post = self.blog_service
            .update_post(user_id, req.id as i64, req.title, req.content)
            .await
            .map_err(blog_error_to_status)?;

        Ok(Response::new(PostResponse {
            post: Some(post_to_proto(post)),
        }))
    }

    async fn delete_post(&self, request: Request<DeletePostRequest>) -> Result<Response<()>, Status> {
        let user_id = self.verify_auth(&request)?;
        let req = request.into_inner();

        self.blog_service
            .delete_post(user_id, req.id as i64)
            .await
            .map_err(blog_error_to_status)?;

        Ok(Response::new(()))
    }

    async fn list_posts(&self, request: Request<ListPostsRequest>) -> Result<Response<ListPostsResponse>, Status> {
        let req = request.into_inner();

        let limit = if req.limit == 0 { 10 } else { req.limit };
        let offset = req.offset;

        let (total, posts) = self.blog_service
            .list_posts(limit, offset)
            .await
            .map_err(blog_error_to_status)?;

        Ok(Response::new(ListPostsResponse {
            posts: posts.into_iter().map(post_to_proto).collect(),
            total: total as u64,
            limit: limit as u64,
            offset: offset as u64,
        }))
    }
}

fn blog_error_to_status(err: BlogError) -> Status {
    match err {
        BlogError::UserNotFound => Status::not_found("user not found"),
        BlogError::UserAlreadyExists => Status::already_exists("user already exists"),
        BlogError::InvalidCredentials => Status::unauthenticated("invalid credentials"),
        BlogError::PostNotFound => Status::not_found("post not found"),
        BlogError::Forbidden => Status::permission_denied("forbidden"),
        BlogError::Database(e) => Status::internal(e),
        BlogError::Internal(e) => Status::internal(e),
    }
}

fn user_to_proto(user: crate::domain::user::User) -> User {
    User {
        id: user.id,
        username: user.username,
        email: user.email,
        created_at: Some(datetime_to_timestamp(user.created_at)),
    }
}

fn post_to_proto(post: crate::domain::post::Post) -> Post {
    Post {
        id: post.id,
        author_id: post.author_id,
        title: post.title,
        content: post.content,
        created_at: Some(datetime_to_timestamp(post.created_at)),
        updated_at: Some(datetime_to_timestamp(post.updated_at)),
    }
}

fn datetime_to_timestamp(dt: DateTime<Utc>) -> Timestamp {
    Timestamp {
        seconds: dt.timestamp(),
        nanos: dt.timestamp_subsec_nanos() as i32,
    }
}