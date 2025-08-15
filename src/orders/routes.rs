use crate::{
    core::error::AppError,
    orders::{models::CreateOrderRequest, services::OrderService},
    AppState,
};
use actix_web::{web, HttpRequest, HttpResponse, Result};
use uuid::Uuid;

/// Create a new order
#[utoipa::path(
    post,
    path = "/api/v1/orders",
    tag = "orders",
    request_body = CreateOrderRequest,
    responses(
        (status = 201, description = "Order created successfully", body = OrderResponse)
    )
)]
pub async fn create_order(
    data: web::Data<AppState>,
    request: web::Json<CreateOrderRequest>,
    _req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // In a real implementation, extract user_id from JWT token
    let user_id = Uuid::new_v4(); // Mock user ID for demo

    let order_response =
        OrderService::create_order(&data.db, user_id, request.into_inner()).await?;
    Ok(HttpResponse::Created().json(order_response))
}

/// Get order by ID
pub async fn get_order(
    data: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let order_id = path.into_inner();
    let order_response = OrderService::get_order_by_id(&data.db, order_id).await?;
    Ok(HttpResponse::Ok().json(order_response))
}

/// Get user's orders
pub async fn get_user_orders(
    data: web::Data<AppState>,
    _req: HttpRequest,
) -> Result<HttpResponse, AppError> {
    // In a real implementation, extract user_id from JWT token
    let user_id = Uuid::new_v4(); // Mock user ID for demo

    let orders = OrderService::get_user_orders(&data.db, user_id).await?;
    Ok(HttpResponse::Ok().json(orders))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/orders")
            .route("", web::post().to(create_order))
            .route("", web::get().to(get_user_orders))
            .route("/{id}", web::get().to(get_order)),
    );
}
