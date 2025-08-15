use crate::{
    core::error::AppError,
    shipping::{
        db,
        models::{ShippingCalculateRequest, ShippingRateResponse},
    },
};
use sqlx::PgPool;

pub struct ShippingService;

impl ShippingService {
    pub async fn calculate_shipping_rates(
        pool: &PgPool,
        request: ShippingCalculateRequest,
    ) -> Result<Vec<ShippingRateResponse>, AppError> {
        // Calculate total weight
        let total_weight: i32 = request
            .items
            .iter()
            .map(|item| item.weight_grams * item.quantity)
            .sum();

        // Validate destination
        if request.destination.country.is_empty() {
            return Err(AppError::ValidationError(
                "Destination country is required".to_string(),
            ));
        }

        // Get base shipping rates
        let mut rates = db::get_shipping_rates(pool).await?;

        // Apply weight-based pricing logic
        for rate in &mut rates {
            // Base rate adjustment based on weight
            let weight_surcharge = Self::calculate_weight_surcharge(total_weight);
            rate.rate += weight_surcharge;

            // International shipping surcharge
            if request.destination.country.to_lowercase() != "us" {
                rate.rate += 1500; // $15.00 international surcharge
                rate.estimated_days += 5; // Additional days for international
            }

            // Remote area surcharge (simplified logic)
            if Self::is_remote_area(&request.destination.postal_code) {
                rate.rate += 500; // $5.00 remote area surcharge
                rate.estimated_days += 2;
            }
        }

        let response: Vec<ShippingRateResponse> =
            rates.into_iter().map(ShippingRateResponse::from).collect();
        Ok(response)
    }

    fn calculate_weight_surcharge(weight_grams: i32) -> i64 {
        // Simple weight-based pricing
        match weight_grams {
            0..=500 => 0,       // No surcharge for light items
            501..=1000 => 200,  // $2.00 surcharge
            1001..=2000 => 500, // $5.00 surcharge
            _ => 1000,          // $10.00 surcharge for heavy items
        }
    }

    fn is_remote_area(postal_code: &str) -> bool {
        // Simplified remote area detection
        // In reality, this would use a comprehensive database
        postal_code.starts_with("99") || postal_code.starts_with("96")
    }

    pub async fn create_shipment(
        pool: &PgPool,
        order_id: uuid::Uuid,
        carrier: String,
    ) -> Result<uuid::Uuid, AppError> {
        // Generate tracking number (in real implementation, this would come from carrier API)
        let tracking_number = format!(
            "{}{}",
            carrier.to_uppercase(),
            uuid::Uuid::new_v4().to_string().replace("-", "")[..10].to_uppercase()
        );

        let shipment_id = db::create_shipment(pool, order_id, carrier, tracking_number).await?;
        Ok(shipment_id)
    }
}
