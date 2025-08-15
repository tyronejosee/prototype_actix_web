use crate::{
    core::error::AppError,
    users::{
        db,
        models::{AuthResponse, Claims, LoginRequest, RegisterRequest, User, UserResponse},
    },
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::{Duration, Utc};
use jsonwebtoken::{encode, EncodingKey, Header};
use sqlx::PgPool;
use uuid::Uuid;

pub struct UserService;

impl UserService {
    pub async fn register(
        pool: &PgPool,
        jwt_secret: &str,
        request: RegisterRequest,
    ) -> Result<AuthResponse, AppError> {
        // Validate email format
        if !request.email.contains('@') {
            return Err(AppError::ValidationError(
                "Invalid email format".to_string(),
            ));
        }

        // Check if user already exists
        if let Some(_) = db::get_user_by_email(pool, &request.email).await? {
            return Err(AppError::ValidationError("User already exists".to_string()));
        }

        // Hash password
        let password_hash = hash(&request.password, DEFAULT_COST)
            .map_err(|_| AppError::InternalError("Failed to hash password".to_string()))?;

        // Create user
        let user = db::create_user(pool, request, password_hash).await?;

        // Generate JWT token
        let token = Self::generate_jwt_token(&user, jwt_secret)?;

        Ok(AuthResponse {
            token,
            user: UserResponse::from(user),
        })
    }

    pub async fn login(
        pool: &PgPool,
        jwt_secret: &str,
        request: LoginRequest,
    ) -> Result<AuthResponse, AppError> {
        // Get user by email
        let user = db::get_user_by_email(pool, &request.email)
            .await?
            .ok_or_else(|| AppError::AuthError("Invalid credentials".to_string()))?;

        // Verify password
        let password_valid = verify(&request.password, &user.password_hash)
            .map_err(|_| AppError::InternalError("Failed to verify password".to_string()))?;

        if !password_valid {
            return Err(AppError::AuthError("Invalid credentials".to_string()));
        }

        if !user.is_active {
            return Err(AppError::AuthError("Account is deactivated".to_string()));
        }

        // Generate JWT token
        let token = Self::generate_jwt_token(&user, jwt_secret)?;

        Ok(AuthResponse {
            token,
            user: UserResponse::from(user),
        })
    }

    pub async fn get_user_profile(pool: &PgPool, user_id: Uuid) -> Result<UserResponse, AppError> {
        let user = db::get_user_by_id(pool, user_id)
            .await?
            .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

        Ok(UserResponse::from(user))
    }

    fn generate_jwt_token(user: &User, jwt_secret: &str) -> Result<String, AppError> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::hours(24))
            .expect("valid timestamp")
            .timestamp() as usize;

        let claims = Claims {
            sub: user.id.to_string(),
            email: user.email.clone(),
            exp: expiration,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(jwt_secret.as_ref()),
        )
        .map_err(|_| AppError::InternalError("Failed to generate token".to_string()))
    }
}
