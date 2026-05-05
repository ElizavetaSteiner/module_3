use std::sync::Arc;

use actix_cors::Cors;
use actix_web::{App, HttpServer, http::header, middleware::{DefaultHeaders, Logger}, web};
use anyhow::Ok;
use tonic::transport::Server;
use tracing::error;

use crate::{application::{auth_service::AuthService, blog_service::BlogService}, blog::blog_service_server::BlogServiceServer, data::{post_repository::PostgresPostRepository, user_repository::{PostgresUserRepository, UserRepository}}, infrastructure::{config::AppConfig, database::{create_pool, run_migrations}, jwt::JwtService, logging::init_logging}, presentation::{grpc_service::BlogGrpcService, http_handlers, middleware::{RequestIdMiddleware, TimingMiddleware}}};

pub mod application;
pub mod data;
pub mod domain;
pub mod infrastructure;
pub mod presentation;
pub mod tests;

pub mod blog {
    tonic::include_proto!("blog");
}

#[actix_web::main]
async fn main() -> anyhow::Result<()>{
    init_logging();

    let config = AppConfig::from_env().expect("invalid configuration");
    let pool = create_pool(&config.database_url)
        .await
        .expect("failed to connect to database");
    run_migrations(&pool).await.expect("failed to run migrations");

    let jwt_svc = JwtService::new(&config.jwt_secret);
    let user_repo: Arc<dyn UserRepository> = Arc::new(PostgresUserRepository::new(pool.clone()));
    let post_repo = Arc::new(PostgresPostRepository::new(pool.clone()));
    let auth_svc = Arc::new(AuthService::new(user_repo, jwt_svc.clone()));
    let blog_svc = BlogService::new(Arc::clone(&post_repo));

    let config_data = config.clone();
    let http_auth_service = auth_svc.clone();
    let http_blog_service = blog_svc.clone();
    let http_jwt_svc = Arc::new(jwt_svc.clone());

    let http_server = HttpServer::new(move || {
        let cors = build_cors(&config_data);
        App::new()
            .wrap(Logger::default())
            .wrap(RequestIdMiddleware)
            .wrap(TimingMiddleware)
            .wrap(DefaultHeaders::new()
                .add(("X-Content-Type-Options", "nosniff"))
                .add(("Referrer-Policy", "no-referrer"))
                .add(("Permissions-Policy", "geolocation=()"))
                .add(("Cross-Origin-Opener-Policy", "same-origin")))
            .wrap(cors)
            .app_data(web::Data::new(http_auth_service.clone()))
            .app_data(web::Data::new(http_blog_service.clone()))
            .app_data(web::Data::new(Arc::clone(&http_jwt_svc)))
            .service(
                web::scope("/api")
                    .service(http_handlers::scope())
            )
    })
    .bind((config.http_host.as_str(), config.http_port))?
    .run();

    let grpc_svc = BlogGrpcService::new(auth_svc.clone(), blog_svc.clone(), jwt_svc.clone());
    let grpc_server = Server::builder()
        .add_service(BlogServiceServer::new(grpc_svc))
        .serve(config.grpc_addr);

    tokio::select! {
        result = http_server => {
            if let Err(e) = result {
                error!("HTTP server failed: {e}");
                return Err(e.into());
            }
        }

        result = grpc_server => {
            if let Err(e) = result {
                error!("gRPC server failed: {e}");
                return Err(e.into());
            }
        }
    }

    Ok(())
}

fn build_cors(config: &AppConfig) -> Cors {
    let mut cors = Cors::default()
        .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
        .allowed_headers(vec![
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
        ])
        .supports_credentials()
        .max_age(3600);

    for origin in &config.cors_origins {
        cors = cors.allowed_origin(origin);
    }
    cors
}
