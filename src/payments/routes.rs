use crate::{
    core::error::AppError,
    payments::{
        models::{ConfirmPaymentRequest, CreatePaymentRequest},
        services::PaymentService,
    },
    AppState,
};
use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;

/// Create a payment intent
#[utoipa::path(
    post,
    path = "/api/v1/payments/intents",
    tag = "payments",
    request_body = CreatePaymentRequest,
    responses(
        (status = 201, description = "Payment intent created successfully", body = PaymentIntentResponse)
    )
)]
pub async fn create_payment_intent(
    data: web::Data<AppState>,
    request: web::Json<CreatePaymentRequest>,
) -> Result<HttpResponse, AppError> {
    let payment_response =
        PaymentService::create_payment_intent(&data.db, request.into_inner()).await?;
    Ok(HttpResponse::Created().json(payment_response))
}

/// Confirm a payment
pub async fn confirm_payment(
    data: web::Data<AppState>,
    path: web::Path<Uuid>,
    request: web::Json<ConfirmPaymentRequest>,
) -> Result<HttpResponse, AppError> {
    let payment_id = path.into_inner();
    let payment_response =
        PaymentService::confirm_payment(&data.db, payment_id, request.into_inner()).await?;
    Ok(HttpResponse::Ok().json(payment_response))
}

/// Get payment intent by ID
pub async fn get_payment_intent(
    data: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let payment_id = path.into_inner();
    let payment_response = PaymentService::get_payment_intent(&data.db, payment_id).await?;
    Ok(HttpResponse::Ok().json(payment_response))
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/payments")
            .route("/intents", web::post().to(create_payment_intent))
            .route("/intents/{id}", web::get().to(get_payment_intent))
            .route("/intents/{id}/confirm", web::post().to(confirm_payment)),
    );
}
