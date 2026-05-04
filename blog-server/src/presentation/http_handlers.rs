use std::sync::Arc;

use actix_web::{HttpMessage, HttpRequest, HttpResponse, Responder, Scope, delete, get, post, put, web};
use actix_web_httpauth::middleware::HttpAuthentication;
use tracing::info;

use crate::application::auth_service::AuthService;
use crate::application::blog_service::BlogService;
use crate::data::post_repository::PostgresPostRepository;
use crate::domain::error::BlogError;
use crate::presentation::dto::{AuthResponse, ListPostsQuery, ListPostsResponse, LoginRequest, PostRequest, PostResponse, RegisterRequest, UserResponse};
use crate::presentation::middleware::{AuthenticatedUser, jwt_validator};

pub fn scope() -> Scope {
    web::scope("")
        .service(register)
        .service(login)
        .service(list_posts)
        .service(get_post)
        .service(
            web::scope("")
                .wrap(HttpAuthentication::bearer(jwt_validator))
                .service(create_post)
                .service(update_post)
                .service(delete_post)
        )
}

#[post("/auth/register")]
async fn register(
    service: web::Data<Arc<AuthService>>,
    payload: web::Json<RegisterRequest>,
) -> Result<impl Responder, BlogError> {
    let (token, user) = service.register(
        payload.username.clone(),
        payload.email.clone(),
        payload.password.clone(),
    ).await?;
    info!(user_id = %user.id, username = %user.username, "user registered");

    Ok(HttpResponse::Created().json(AuthResponse {
        token,
        user: UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        },
    }))
}

#[post("/auth/login")]
async fn login(
    service: web::Data<Arc<AuthService>>,
    payload: web::Json<LoginRequest>,
) -> Result<impl Responder, BlogError> {
    let (token, user) = service.login(&payload.username, &payload.password).await?;
    info!(user_id = %user.id, username = %user.username, "user logged in");
    Ok(HttpResponse::Ok().json(AuthResponse {
        token,
        user: UserResponse {
            id: user.id,
            username: user.username,
            email: user.email,
            created_at: user.created_at,
        },
    }))
}


#[post("/posts")]
async fn create_post(
    req: HttpRequest,
    user: AuthenticatedUser,
    blog_svc: web::Data<BlogService<PostgresPostRepository>>,
    payload: web::Json<PostRequest>,
) -> Result<impl Responder, BlogError> {
    let post = blog_svc.create_post(user.user_id, payload.title.clone(), payload.content.clone()).await?;
    let response = PostResponse::from(post.clone());
    info!(
        request_id = %request_id(&req),
        user_id = %user.user_id,
        post = %post.id,
        "post created"
    );
    Ok(HttpResponse::Created().json(response))
}

#[get("/posts")]
async fn list_posts(
    req: HttpRequest,
    query: web::Query<ListPostsQuery>,
    blog_svc: web::Data<BlogService<PostgresPostRepository>>,
) -> Result<impl Responder, BlogError> {
    let limit = query.limit.unwrap_or(10).clamp(1, 100);
    let offset = query.offset.unwrap_or(0);

    let (total, posts) = blog_svc.list_posts(limit, offset).await?;
    info!(
        request_id = %request_id(&req),
        total = %total,
        "posts"
    );
    Ok(HttpResponse::Ok().json(ListPostsResponse {
        total,
        limit,
        offset,
        posts: posts.into_iter().map(|p| PostResponse::from(p)).collect(),
    }))
}

#[get("/posts/{id}")]
async fn get_post(
    req: HttpRequest,
    post_id: web::Path<i64>,
    blog_svc: web::Data<BlogService<PostgresPostRepository>>,
) -> Result<impl Responder, BlogError> {
    let post = blog_svc.get_post(post_id.into_inner()).await?;
    let response = PostResponse::from(post.clone());
    info!(
        request_id = %request_id(&req),
        post = %post.id,
        "post fetched"
    );
    Ok(HttpResponse::Ok().json(response))
}

#[put("/posts/{id}")]
async fn update_post(
    req: HttpRequest,
    user: AuthenticatedUser,
    post_id: web::Path<i64>,
    blog_svc: web::Data<BlogService<PostgresPostRepository>>,
    payload: web::Json<PostRequest>,
) -> Result<impl Responder, BlogError> {
    let post = blog_svc.update_post(
        user.user_id,
        post_id.into_inner(),
        payload.title.clone(),
        payload.content.clone(),
    ).await?;
    let response = PostResponse::from(post.clone());
    info!(
        request_id = %request_id(&req),
        user_id = %user.user_id,
        post = %post.id,
        "post updated"
    );
    Ok(HttpResponse::Ok().json(response))
}

#[delete("/posts/{id}")]
async fn delete_post(
    req: HttpRequest,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    blog_svc: web::Data<BlogService<PostgresPostRepository>>,
) -> Result<impl Responder, BlogError> {
    let post_id = path.into_inner();
    blog_svc.delete_post(user.user_id, post_id).await?;
    info!(
        request_id = %request_id(&req),
        user_id = %user.user_id,
        post = %post_id,
        "post deleted"
    );
    Ok(HttpResponse::NoContent().finish())
}

fn request_id(req: &HttpRequest) -> String {
    req.extensions()
        .get::<crate::presentation::middleware::RequestId>()
        .map(|rid| rid.0.clone())
        .unwrap_or_else(|| "unknown".into())
}