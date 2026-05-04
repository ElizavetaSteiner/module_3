use gloo_net::http::Request;

use crate::models::{AuthResponse, PostRequest, PostResponse, ListPostsQuery, ListPostsResponse, LoginRequest, RegisterRequest};

const API_BASE: &str = "http://localhost:8080/api";

pub async fn register(req_data: RegisterRequest) -> Result<AuthResponse, String> {
    Request::post(&format!("{API_BASE}/auth/register"))
        .json(&req_data)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<AuthResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn login(data: LoginRequest) -> Result<AuthResponse, String> {
    let res = Request::post(&format!("{API_BASE}/auth/login"))
        .json(&data)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    match res.status() {
        200 => res
            .json::<AuthResponse>()
            .await
            .map_err(|e| e.to_string()),

        400 => Err("Некорректные данные для входа".into()),
        401 => Err("Неверный username или password".into()),
        404 => Err("Пользователь не найден".into()),

        status => {
            let text = res.text().await.unwrap_or_default();
            Err(format!("Ошибка входа: {status} {text}"))
        }
    }
}

pub async fn create_post(token: &str, req_data: PostRequest) -> Result<PostResponse, String> {
    Request::post(&format!("{API_BASE}/posts"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(&req_data)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PostResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn get_post(id: i64) -> Result<PostResponse, String> {
    Request::get(&format!("{API_BASE}/posts/{id}"))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?
}

pub async fn update_post(token: &str, id: i64, req_data: PostRequest) -> Result<PostResponse, String> {
    Request::put(&format!("{API_BASE}/posts/{id}"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(&req_data)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<PostResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn delete_post(token: &str, id: i64) -> Result<(), String> {
    Request::delete(&format!("{API_BASE}/posts/{id}"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn list_posts(query: ListPostsQuery) -> Result<ListPostsResponse, String> {
    Request::get(&format!("{API_BASE}/posts"))
        .query([
            ("limit", query.limit.to_string()),
            ("offset", query.offset.to_string()),
        ])
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())
}