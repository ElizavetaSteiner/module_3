use std::sync::Arc;

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use tracing::instrument;

use crate::data::user_repository::UserRepository;
use crate::domain::{user::User, error::BlogError};
use crate::infrastructure::jwt::JwtService;

#[derive(Clone)]
pub struct AuthService {
    repo: Arc<dyn UserRepository>,
    jwt_svc: JwtService,
}

impl AuthService
{
    pub fn new(repo: Arc<dyn UserRepository>, jwt_svc: JwtService) -> Self {
        Self { repo, jwt_svc }
    }

    pub async fn get_user_by_id(&self, id: i64) -> Result<User, BlogError> {
        self.repo
            .find_by_id(id)
            .await?
            .ok_or(BlogError::UserNotFound)
    }

    #[instrument(skip(self, password))]
    pub async fn register(
        &self,
        username: String,
        email: String,
        password: String,
    ) -> Result<(String, User), BlogError> {
        if self.repo.find_by_username(&username).await?.is_some() {
            return Err(BlogError::UserAlreadyExists);
        }
        if self.repo.find_by_email(&email).await?.is_some() {
            return Err(BlogError::UserAlreadyExists);
        }

        let hash = hash_password(&password)
            .map_err(|e| BlogError::Internal(e.to_string()))?;

        let user = self.repo.create(&username, &email.to_lowercase(), &hash).await?;

        let token = self.jwt_svc.generate_token(user.id, &user.username)
            .map_err(|e| BlogError::Internal(e.to_string()))?;

        Ok((token, user))
    }

    #[instrument(skip(self, password))]
    pub async fn login(
        &self,
        username: &str,
        password: &str,
    ) -> Result<(String, User), BlogError> {
        let user = self.repo
            .find_by_username(username)
            .await?
            .ok_or(BlogError::InvalidCredentials)?;

        let valid = verify_password(password, &user.password_hash)
            .map_err(|e| BlogError::Internal(e.to_string()))?;
        if !valid {
            return Err(BlogError::InvalidCredentials);
        }

        let token = self.jwt_svc
            .generate_token(user.id, &user.username)
            .map_err(|e| BlogError::Internal(e.to_string()))?;

        Ok((token, user))
    }
}

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(password.as_bytes(), &salt)?.to_string();
    Ok(hash)
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed = PasswordHash::new(hash)?;
    let argon2 = Argon2::default();
    Ok(argon2.verify_password(password.as_bytes(), &parsed).is_ok())
}
