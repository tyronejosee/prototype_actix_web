use crate::{
    core::error::AppError,
    orders::services::OrderService,
    payments::{
        db,
        models::{
            ConfirmPaymentRequest, CreatePaymentRequest, PaymentIntentResponse, PaymentStatus,
        },
    },
};
use sqlx::PgPool;
use uuid::Uuid;

pub struct PaymentService;

impl PaymentService {
    pub async fn create_payment_intent(
        pool: &PgPool,
        request: CreatePaymentRequest,
    ) -> Result<PaymentIntentResponse, AppError> {
        // Verify order exists and get total amount
        let order = OrderService::get_order_by_id(pool, request.order_id).await?;

        // Generate client secret (in real implementation, this would be from payment processor)
        let client_secret = format!(
            "pi_{}_secret_{}",
            Uuid::new_v4().to_string().replace("-", ""),
            Uuid::new_v4().to_string().replace("-", "")
        );

        let payment_intent = db::create_payment_intent(
            pool,
            request.order_id,
            order.total_amount,
            "usd".to_string(),
            request.payment_method,
            client_secret,
        )
        .await?;

        Ok(PaymentIntentResponse::from(payment_intent))
    }

    pub async fn confirm_payment(
        pool: &PgPool,
        payment_id: Uuid,
        _request: ConfirmPaymentRequest,
    ) -> Result<PaymentIntentResponse, AppError> {
        // In a real implementation, this would communicate with payment processor
        // For demo purposes, we'll simulate payment success

        let payment_intent = db::get_payment_intent_by_id(pool, payment_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Payment intent not found".to_string()))?;

        if payment_intent.status != PaymentStatus::Pending {
            return Err(AppError::ValidationError(
                "Payment intent cannot be confirmed".to_string(),
            ));
        }

        // Simulate payment processing (90% success rate for demo)
        let success = rand::random::<f32>() > 0.1;
        let new_status = if success {
            PaymentStatus::Succeeded
        } else {
            PaymentStatus::Failed
        };

        let updated_payment = db::update_payment_status(pool, payment_id, new_status).await?;

        // If payment succeeded, update order status
        if updated_payment.status == PaymentStatus::Succeeded {
            use crate::orders::models::OrderStatus;
            OrderService::update_order_status(
                pool,
                updated_payment.order_id,
                OrderStatus::Confirmed,
            )
            .await?;
        }

        Ok(PaymentIntentResponse::from(updated_payment))
    }

    pub async fn get_payment_intent(
        pool: &PgPool,
        payment_id: Uuid,
    ) -> Result<PaymentIntentResponse, AppError> {
        let payment_intent = db::get_payment_intent_by_id(pool, payment_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Payment intent not found".to_string()))?;

        Ok(PaymentIntentResponse::from(payment_intent))
    }
}
