#[cfg(test)]
mod tests_jwt {
    use crate::infrastructure::jwt::JwtService;

    #[test]
    fn generate_and_verify_token() {
        let secret = "test-secret";
        let jwt_svc = JwtService::new(&secret);

        let token = jwt_svc.generate_token(1, secret).unwrap();

        let claims = jwt_svc.verify_token(&token).unwrap();

        assert_eq!(claims.user_id, 1);
    }

    #[test]
    fn invalid_token_fails() {
        let secret = "test-secret";
        let jwt_svc = JwtService::new(&secret);
        let result = jwt_svc.verify_token("invalid.token");

        assert!(result.is_err());
    }
}

#[cfg(test)]
mod tests_headers {
    use actix_web::{App, HttpResponse, test, web};
    use actix_web::http::StatusCode;
    use crate::presentation::middleware::RequestIdMiddleware;

    #[actix_web::test]
    async fn request_id_middleware_uses_existing_request_id() {
        let app = test::init_service(
            App::new()
                .wrap(RequestIdMiddleware)
                .route("/", web::get().to(|| async { HttpResponse::Ok() })),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/")
            .insert_header(("x-request-id", "test-request-id"))
            .to_request();

        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers().get("x-request-id").unwrap(),
            "test-request-id"
        );
    }

    #[actix_web::test]
    async fn request_id_middleware_generates_request_id_when_missing() {
        let app = test::init_service(
            App::new()
                .wrap(RequestIdMiddleware)
                .route("/", web::get().to(|| async { HttpResponse::Ok() })),
        )
        .await;

        let req = test::TestRequest::get().uri("/").to_request();
        let resp = test::call_service(&app, req).await;

        assert_eq!(resp.status(), StatusCode::OK);
        assert!(resp.headers().contains_key("x-request-id"));
        assert!(!resp.headers().get("x-request-id").unwrap().is_empty());
    }

}