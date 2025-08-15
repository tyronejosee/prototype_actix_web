use crate::{
    core::error::AppError,
    users::{
        models::{LoginRequest, RegisterRequest},
        services::UserService,
    },
    AppState,
};
use actix_web::{web, HttpResponse, Result};

/// Register a new user
#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "users",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered successfully", body = AuthResponse)
    )
)]
pub async fn register(
    data: web::Data<AppState>,
    request: web::Json<RegisterRequest>,
) -> Result<HttpResponse, AppError> {
    let auth_response =
        UserService::register(&data.db, &data.config.jwt_secret, request.into_inner()).await?;
    Ok(HttpResponse::Created().json(auth_response))
}

/// Login user
#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "users",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = AuthResponse)
    )
)]
pub async fn login(
    data: web::Data<AppState>,
    request: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let auth_response =
        UserService::login(&data.db, &data.config.jwt_secret, request.into_inner()).await?;
    Ok(HttpResponse::Ok().json(auth_response))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(register))
            .route("/login", web::post().to(login)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};

    #[actix_rt::test]
    async fn test_auth_routes() {
        let app = test::init_service(App::new().configure(config)).await;

        let req = test::TestRequest::post().uri("/auth/register").to_request();

        let _resp = test::call_service(&app, req).await;
    }
}
