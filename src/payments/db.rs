use crate::{
    core::error::AppError,
    payments::models::{PaymentIntent, PaymentStatus},
};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_payment_intent(
    pool: &PgPool,
    order_id: Uuid,
    amount: i64,
    currency: String,
    payment_method: Option<String>,
    client_secret: String,
) -> Result<PaymentIntent, AppError> {
    let payment_intent = sqlx::query_as!(
        PaymentIntent,
        r#"
        INSERT INTO payment_intents (order_id, amount, currency, status, payment_method, client_secret)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, order_id, amount, currency, status as "status: PaymentStatus", payment_method, client_secret, created_at, updated_at
        "#,
        order_id,
        amount,
        currency,
        PaymentStatus::Pending as PaymentStatus,
        payment_method,
        client_secret
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(payment_intent)
}

pub async fn get_payment_intent_by_id(
    pool: &PgPool,
    payment_id: Uuid,
) -> Result<Option<PaymentIntent>, AppError> {
    let payment_intent = sqlx::query_as!(
        PaymentIntent,
        r#"
        SELECT id, order_id, amount, currency, status as "status: PaymentStatus", payment_method, client_secret, created_at, updated_at
        FROM payment_intents
        WHERE id = $1
        "#,
        payment_id
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(payment_intent)
}

pub async fn update_payment_status(
    pool: &PgPool,
    payment_id: Uuid,
    new_status: PaymentStatus,
) -> Result<PaymentIntent, AppError> {
    let payment_intent = sqlx::query_as!(
        PaymentIntent,
        r#"
        UPDATE payment_intents
        SET status = $1, updated_at = NOW()
        WHERE id = $2
        RETURNING id, order_id, amount, currency, status as "status: PaymentStatus", payment_method, client_secret, created_at, updated_at
        "#,
        new_status as PaymentStatus,
        payment_id
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(payment_intent)
}
