use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ShippingRate {
    pub id: Uuid,
    pub carrier: String,
    pub service_type: String,
    pub rate: i64, // in cents
    pub estimated_days: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ShippingCalculateRequest {
    pub destination: ShippingAddress,
    pub items: Vec<ShippingItem>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ShippingAddress {
    pub street: String,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub country: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ShippingItem {
    pub product_id: Uuid,
    pub quantity: i32,
    pub weight_grams: i32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ShippingRateResponse {
    pub carrier: String,
    pub service_type: String,
    pub rate: i64,
    pub estimated_days: i32,
}

impl From<ShippingRate> for ShippingRateResponse {
    fn from(rate: ShippingRate) -> Self {
        Self {
            carrier: rate.carrier,
            service_type: rate.service_type,
            rate: rate.rate,
            estimated_days: rate.estimated_days,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Shipment {
    pub id: Uuid,
    pub order_id: Uuid,
    pub carrier: String,
    pub tracking_number: String,
    pub status: ShipmentStatus,
    pub shipped_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "shipment_status", rename_all = "lowercase")]
pub enum ShipmentStatus {
    Pending,
    InTransit,
    Delivered,
    Exception,
}
