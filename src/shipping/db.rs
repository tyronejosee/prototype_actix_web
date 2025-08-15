use crate::{
    core::error::AppError,
    shipping::models::{Shipment, ShippingRate},
};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn get_shipping_rates(pool: &PgPool) -> Result<Vec<ShippingRate>, AppError> {
    let rates = sqlx::query_as!(
        ShippingRate,
        "SELECT id, carrier, service_type, rate, estimated_days, created_at FROM shipping_rates ORDER BY rate ASC"
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(rates)
}

pub async fn create_shipment(
    pool: &PgPool,
    order_id: Uuid,
    carrier: String,
    tracking_number: String,
) -> Result<Uuid, AppError> {
    let shipment = sqlx::query!(
        r#"
        INSERT INTO shipments (order_id, carrier, tracking_number, status)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
        order_id,
        carrier,
        tracking_number,
        ShipmentStatus::Pending as ShipmentStatus
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(shipment.id)
}

pub async fn get_shipment_by_order_id(
    pool: &PgPool,
    order_id: Uuid,
) -> Result<Option<Shipment>, AppError> {
    let shipment = sqlx::query_as!(
        Shipment,
        r#"
        SELECT id, order_id, carrier, tracking_number, status as "status: ShipmentStatus", shipped_at, delivered_at, created_at, updated_at
        FROM shipments
        WHERE order_id = $1
        "#,
        order_id
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(shipment)
}
