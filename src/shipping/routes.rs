use crate::{
    core::error::AppError,
    shipping::{models::ShippingCalculateRequest, services::ShippingService},
    AppState,
};
use actix_web::{web, HttpResponse, Result};

/// Calculate shipping rates
#[utoipa::path(
    post,
    path = "/api/v1/shipping/calculate",
    tag = "shipping",
    request_body = ShippingCalculateRequest,
    responses(
        (status = 200, description = "Shipping rates calculated successfully", body = [ShippingRateResponse])
    )
)]
pub async fn calculate_shipping(
    data: web::Data<AppState>,
    request: web::Json<ShippingCalculateRequest>,
) -> Result<HttpResponse, AppError> {
    let rates = ShippingService::calculate_shipping_rates(&data.db, request.into_inner()).await?;
    Ok(HttpResponse::Ok().json(rates))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/shipping").route("/calculate", web::post().to(calculate_shipping)));
}
